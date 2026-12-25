//! Entries of time: those that someone worked, which of them still run, and those saved to start
//! others from.

use ankurah::View;
use ankurah_commons::records::FractionalPosition;
use koinon_commons::records::{Replaces, Template};

use crate::*;

/// The components that every saved entry carries.
type SavedEntry = (TimeEntry, Template, ScopeMember, Ownership, Billable, FractionalPosition, Created);

fn saved() -> SavedEntry {
    let (member, position) = (ScopeMember { scope: project() }, FractionalPosition { key: "V".into() });
    (TimeEntry {}, Template {}, member, owned(), Billable { billable: false }, position, created())
}

/// The entries of the worker's time that `condition` holds for.
async fn time_worked(context: &Context, condition: &str) -> Outcome<Vec<EntityId>> {
    let selection = format!("performed_by = ? AND {condition}");
    let found = context.fetch::<(TimeEntry, PerformedBy, Span)>((selection, worker())).await?;
    Ok(found.iter().map(|(entry, ..)| entry.id()).collect())
}

#[tokio::test]
async fn a_time_entry_says_who_worked_when_on_what_whether_it_is_charged_and_whose_record_it_is() -> Outcome {
    on_each_engine(async |context| {
        make(&context, worked(at(0), Some(at(90)))).await?;
        let found = context.fetch::<WorkedEntry>((
            "performed_by = ? AND started = ? AND ended = ? AND time_zone = 'Pacific/Auckland' AND capture = 'timer' \
             AND scope = ? AND owner = ? AND billable = true AND created = ? AND by = ?",
            worker(),
            at(0).unix_millis(),
            at(90).unix_millis(),
            project(),
            owner(),
            at(0).unix_millis(),
            worker(),
        ));
        assert_eq!(found.await?.len(), 1);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn an_entry_runs_while_it_has_no_end_and_no_longer_once_it_has_one() -> Outcome {
    on_each_engine(async |context| {
        make_entry(&context, at(-60), Some(at(-5))).await?;
        let entry = make_entry(&context, at(0), None).await?;
        assert_eq!(time_worked(&context, "ended IS NULL").await?, [entry]);

        let transaction = context.begin();
        transaction.get::<Span>(&entry).await?.ended()?.set(&Some(at(25)))?;
        transaction.commit().await?;
        assert!(time_worked(&context, "ended IS NULL").await?.is_empty());
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_correction_is_found_by_the_entry_it_replaces() -> Outcome {
    on_each_engine(async |context| {
        let entry = make_entry(&context, at(0), Some(at(90))).await?;
        let transaction = context.begin();
        let (correction, ..) = transaction.create(&worked(at(0), Some(at(75)))).await?;
        correction.add_components(Replaces { replaces: entry }).await?;
        let correction = correction.id();
        transaction.commit().await?;

        let replacing = async |entry: EntityId| context.fetch::<(TimeEntry, Replaces)>(("replaces = ?", entry)).await;
        assert_eq!(replacing(entry).await?.iter().map(|(found, _)| found.id()).collect::<Vec<_>>(), [correction]);
        assert!(replacing(correction).await?.is_empty(), "nothing has replaced the correction");
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_saved_entry_says_what_a_new_one_starts_with_and_where_it_stands_in_its_list() -> Outcome {
    on_each_engine(async |context| {
        make(&context, saved()).await?;
        let selection = ("scope = ? AND owner = ? AND billable = false AND key = 'V' AND by = ?", project(), owner(), worker());
        assert_eq!(context.fetch::<SavedEntry>(selection).await?.len(), 1);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_query_for_worked_time_leaves_saved_entries_out() -> Outcome {
    on_each_engine(async |context| {
        make(&context, saved()).await?;
        let entry = make_entry(&context, at(0), Some(at(90))).await?;
        assert_eq!(context.fetch::<TimeEntry>("true").await?.len(), 2, "both are time entries");

        assert_eq!(time_worked(&context, "true").await?, [entry], "a saved entry has no span");
        let no_template = "NOT MEMBEROF('org.koinon.commons.records.template')";
        let found = context.fetch::<TimeEntry>(no_template).await?;
        assert_eq!(found.iter().map(View::id).collect::<Vec<_>>(), [entry]);
        Ok(())
    })
    .await
}
