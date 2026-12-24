//! The runs that take files in and out, and what is kept of a file.

use std::collections::BTreeSet;

use ankurah::View;
use ankurah_commons::property::ContentRef;
use koinon_commons::records::{About, ExportRun, ExportedIn, File, FileContent, FileFormat, ImportRun};

use crate::*;

/// What the file of an export run held.
const FILE: &[u8] = b"date,hours\n2027-01-15,1.5\n";

/// Makes an export run that wrote [`FILE`], and says which it is.
async fn exported(context: &Context) -> Outcome<EntityId> {
    let format = FileFormat { file_format: "timesheet_csv".into() };
    let run = (ExportRun {}, format, File { file: ContentRef::to(FILE) }, ScopeMember { scope: space() }, created());
    let transaction = context.begin();
    let id = transaction.create(&run).await?.0.id();
    transaction.commit().await?;
    Ok(id)
}

#[tokio::test]
async fn an_import_run_names_the_file_it_read_and_what_that_was_recognised_as() -> Outcome {
    on_each_engine(async |context| {
        let file = File { file: ContentRef::to(FILE) };
        let format = FileFormat { file_format: "timesheet_csv".into() };
        make(&context, (ImportRun {}, format, file.clone(), ScopeMember { scope: space() }, created())).await?;
        let selection = ("file_format = 'timesheet_csv' AND scope = ? AND by = ?", space(), worker());
        let found = context.fetch::<(ImportRun, FileFormat, File, ScopeMember, Created)>(selection).await?;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].2.to_model()?, file);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_content_of_a_file_is_found_by_its_run_and_comes_with_no_query_for_runs() -> Outcome {
    on_each_engine(async |context| {
        let run = exported(&context).await?;
        let content = FileContent { file_content: FILE.to_vec() };
        let (file, member) = (File { file: ContentRef::to(FILE) }, ScopeMember { scope: space() });
        make(&context, (content, file, About { about: Some(run) }, member, created())).await?;

        let selection = ("about = ? AND scope = ? AND by = ?", run, space(), worker());
        let found = context.fetch::<(FileContent, File, About, ScopeMember, Created)>(selection).await?;
        let [(content, file, ..)] = found.as_slice() else { panic!("one content, not {}", found.len()) };
        assert_eq!(content.file_content()?, FILE);
        assert_eq!(ContentRef::to(&content.file_content()?), file.file()?);

        let runs = context.fetch::<ExportRun>("true").await?;
        assert_eq!(runs.iter().map(View::id).collect::<Vec<_>>(), [run]);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_entry_is_found_by_the_export_run_that_last_wrote_it() -> Outcome {
    on_each_engine(async |context| {
        let entry = make_entry(&context, at(0), Some(at(90))).await?;
        let (first, second) = (exported(&context).await?, exported(&context).await?);
        let written_by = async |run: EntityId| {
            let found = context.fetch::<(TimeEntry, ExportedIn)>(("exported_in = ?", run)).await;
            found.map(|found| found.iter().map(|(entry, _)| entry.id()).collect::<Vec<_>>())
        };

        let transaction = context.begin();
        transaction.get::<TimeEntry>(&entry).await?.add_components(ExportedIn { exported_in: Ref::new(first) }).await?;
        transaction.commit().await?;
        assert_eq!((written_by(first).await?, written_by(second).await?), (vec![entry], vec![]));

        let transaction = context.begin();
        transaction.get::<ExportedIn>(&entry).await?.exported_in()?.set(&Ref::new(second))?;
        transaction.commit().await?;
        assert_eq!((written_by(first).await?, written_by(second).await?), (vec![], vec![entry]));
        Ok(())
    })
    .await
}

// Time that another tool had written out before its records were brought in is named by an export run
// that wrote no file.
#[tokio::test]
async fn an_export_run_that_wrote_no_file_is_found_beside_one_that_did() -> Outcome {
    on_each_engine(async |context| {
        let wrote_a_file = exported(&context).await?;
        let transaction = context.begin();
        let span = Span { started: at(-60), ended: Some(at(0)) };
        let wrote_none = transaction.create(&(ExportRun {}, span, ScopeMember { scope: space() }, created())).await?.0.id();
        transaction.commit().await?;

        let runs = context.fetch::<(ExportRun, ScopeMember, Created)>(("scope = ? AND by = ?", space(), worker())).await?;
        assert_eq!(runs.iter().map(|(run, ..)| run.id()).collect::<BTreeSet<_>>(), [wrote_a_file, wrote_none].into());
        let with_a_file = context.fetch::<(ExportRun, FileFormat, File)>("true").await?;
        assert_eq!(with_a_file.iter().map(|(run, ..)| run.id()).collect::<Vec<_>>(), [wrote_a_file]);
        Ok(())
    })
    .await
}
