//! The runs that take files in and out, and what is kept of a file.

use std::collections::BTreeSet;

use ankurah::View;
use ankurah_commons::{property::ContentRef, records::Closed};
use koinon_commons::records::{About, ExportRun, ExportedIn, File, FileContent, FileFormat, ImportProgress, ImportRun};

use crate::*;

/// What the file of a run held.
const FILE: &[u8] = b"date,hours\n2027-01-15,1.5\n";

/// Makes an export run that wrote [`FILE`], and with it the record of the file's content, and says
/// which run it is.
async fn exported(context: &Context) -> Outcome<EntityId> {
    let format = FileFormat { file_format: "timesheet_csv".into() };
    let (file, member) = (File { file: ContentRef::to(FILE) }, ScopeMember { scope: space() });
    let content = FileContent { file_content: FILE.to_vec() };
    let transaction = context.begin();
    let run = transaction.create(&(ExportRun {}, format, file.clone(), member.clone(), owned(), created())).await?.0.id();
    transaction.create(&(content, file, About { about: Some(run) }, member, owned(), created())).await?;
    transaction.commit().await?;
    Ok(run)
}

/// Makes an import run that has brought in nothing yet of 40 records, and says which run it is.
async fn began_an_import(context: &Context) -> Outcome<EntityId> {
    let progress = ImportProgress { stage: "coming_in".into(), brought_in: 0, planned: 40 };
    let (format, file) = (FileFormat { file_format: "timesheet_csv".into() }, File { file: ContentRef::to(FILE) });
    let transaction = context.begin();
    let member = ScopeMember { scope: space() };
    let run = transaction.create(&(ImportRun {}, progress, format, file, member, owned(), created())).await?.0.id();
    transaction.commit().await?;
    Ok(run)
}

#[tokio::test]
async fn an_import_run_names_the_file_it_read_and_what_that_was_recognised_as() -> Outcome {
    on_each_engine(async |context| {
        let run = began_an_import(&context).await?;
        let selection = ("file_format = 'timesheet_csv' AND scope = ? AND owner = ? AND by = ?", space(), owner(), worker());
        let found = context.fetch::<(ImportRun, ImportProgress, FileFormat, File, ScopeMember, Ownership, Created)>(selection).await?;
        let [(import, _, _, file, ..)] = found.as_slice() else { panic!("one run, not {}", found.len()) };
        assert_eq!((import.id(), file.file()?), (run, ContentRef::to(FILE)));
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_import_is_found_while_it_is_on_its_way_and_no_longer_once_it_is_in_place() -> Outcome {
    on_each_engine(async |context| {
        let run = began_an_import(&context).await?;
        let on_their_way = async || {
            let selection = ("stage != 'in_place' AND scope = ? AND by = ?", space(), worker());
            let found = context.fetch::<(ImportRun, ImportProgress, FileFormat, File, ScopeMember, Created)>(selection).await;
            found.map(|found| found.iter().map(|(run, ..)| run.id()).collect::<Vec<_>>())
        };
        assert_eq!(on_their_way().await?, [run]);

        let transaction = context.begin();
        let progress = transaction.get::<ImportProgress>(&run).await?;
        progress.brought_in()?.set(&40)?;
        progress.stage()?.set(&"in_place".into())?;
        transaction.commit().await?;
        assert!(on_their_way().await?.is_empty());
        let finished = ImportProgress { stage: "in_place".into(), brought_in: 40, planned: 40 };
        assert_eq!(context.get::<ImportProgress>(run).await?.to_model()?, finished);
        Ok(())
    })
    .await
}

// One device keeps an import as it is while another, which does not know of that yet, still counts.
#[tokio::test]
async fn a_stage_and_the_counts_that_two_devices_write_at_once_both_stand() -> Outcome {
    on_each_engine(async |context| {
        let run = began_an_import(&context).await?;
        let (counting, keeping) = (context.begin(), context.begin());
        let counts = counting.get::<ImportProgress>(&run).await?;
        counts.brought_in()?.set(&15)?;
        counts.planned()?.set(&38)?;
        keeping.get::<ImportProgress>(&run).await?.stage()?.set(&"in_place".into())?;
        counting.commit().await?;
        keeping.commit().await?;

        let kept_in_part = ImportProgress { stage: "in_place".into(), brought_in: 15, planned: 38 };
        assert_eq!(context.get::<ImportProgress>(run).await?.to_model()?, kept_in_part);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_content_of_a_file_is_found_by_its_run_and_comes_with_no_query_for_runs() -> Outcome {
    on_each_engine(async |context| {
        let run = exported(&context).await?;
        let selection = ("about = ? AND scope = ? AND owner = ? AND by = ?", run, space(), owner(), worker());
        let found = context.fetch::<(FileContent, File, About, ScopeMember, Ownership, Created)>(selection).await?;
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
async fn an_entry_is_found_by_the_export_run_it_is_billed_on_and_by_another_once_that_was_undone() -> Outcome {
    on_each_engine(async |context| {
        let entry = make_entry(&context, at(0), Some(at(90))).await?;
        let (first, second) = (exported(&context).await?, exported(&context).await?);
        let billed_on = async |run: EntityId| {
            let found = context.fetch::<(TimeEntry, ExportedIn)>(("exported_in = ?", run)).await;
            found.map(|found| found.iter().map(|(entry, _)| entry.id()).collect::<Vec<_>>())
        };

        let transaction = context.begin();
        transaction.get::<TimeEntry>(&entry).await?.add_components(ExportedIn { exported_in: Ref::new(first) }).await?;
        transaction.commit().await?;
        assert_eq!((billed_on(first).await?, billed_on(second).await?), (vec![entry], vec![]));

        let transaction = context.begin();
        let undone = Closed { closed: Some(at(95)), by: Some(worker()), outcome: None, reason: None };
        transaction.get::<ExportRun>(&first).await?.add_components(undone).await?;
        transaction.get::<ExportedIn>(&entry).await?.exported_in()?.set(&Ref::new(second))?;
        transaction.commit().await?;
        assert_eq!((billed_on(first).await?, billed_on(second).await?), (vec![], vec![entry]));
        Ok(())
    })
    .await
}

// Time that was billed before its records were brought in names an export run that wrote no file.
#[tokio::test]
async fn an_export_run_that_wrote_no_file_is_found_beside_one_that_did() -> Outcome {
    on_each_engine(async |context| {
        let wrote_a_file = exported(&context).await?;
        let transaction = context.begin();
        let span = Span { started: at(-60), ended: Some(at(0)) };
        let wrote_none = transaction.create(&(ExportRun {}, span, ScopeMember { scope: space() }, owned(), created())).await?.0.id();
        transaction.commit().await?;

        let of_the_space = ("scope = ? AND owner = ? AND by = ?", space(), owner(), worker());
        let runs = context.fetch::<(ExportRun, ScopeMember, Ownership, Created)>(of_the_space).await?;
        assert_eq!(runs.iter().map(|(run, ..)| run.id()).collect::<BTreeSet<_>>(), [wrote_a_file, wrote_none].into());
        let with_a_file = context.fetch::<(ExportRun, FileFormat, File)>("true").await?;
        assert_eq!(with_a_file.iter().map(|(run, ..)| run.id()).collect::<Vec<_>>(), [wrote_a_file]);
        Ok(())
    })
    .await
}
