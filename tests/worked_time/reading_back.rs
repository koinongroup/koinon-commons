//! Each component as it is written and read again, with every property that an entity may lack both
//! present and absent.

use std::fmt::Debug;

use ankurah::{Component, Mutable, View};
use ankurah_commons::property::ContentRef;
use koinon_commons::{billing::*, identity::*, records::*, scopes::*, work::*};

use crate::*;

/// Makes a record that carries `written` alone, and reads it again from the store.
async fn reads_back<C: Component + Debug + PartialEq>(context: &Context, written: C) -> Outcome {
    let transaction = context.begin();
    let id = transaction.create(&written).await?.id();
    transaction.commit().await?;
    assert_eq!(context.get::<C>(id).await?.to_model()?, written);
    Ok(())
}

#[tokio::test]
async fn what_work_is_billed_at_and_to_whom_reads_back() -> Outcome {
    on_each_engine(async |context| {
        reads_back(&context, AccountingName { accounting_name: Some("Design services".into()) }).await?;
        reads_back(&context, AccountingName { accounting_name: None }).await?;
        reads_back(&context, Billable { billable: true }).await?;
        reads_back(&context, Billable { billable: false }).await?;
        reads_back(&context, BillingDetails {}).await?;
        reads_back(&context, Client {}).await?;
        reads_back(&context, ForClient { client: Some(client()) }).await?;
        reads_back(&context, ForClient { client: None }).await?;
        reads_back(&context, HourlyRate { amount: 100, currency: "XTS".into() }).await?;
        // Due on receipt is a term of its own, and not the lack of one.
        reads_back(&context, PaymentTerms { payment_terms: Some(0) }).await?;
        reads_back(&context, PaymentTerms { payment_terms: None }).await
    })
    .await
}

#[tokio::test]
async fn where_a_party_receives_email_reads_back() -> Outcome {
    on_each_engine(async |context| {
        reads_back(&context, EmailAddress { email_address: Some("accounts@example.com".into()) }).await?;
        reads_back(&context, EmailAddress { email_address: None }).await
    })
    .await
}

#[tokio::test]
async fn a_run_its_file_and_what_it_wrote_read_back() -> Outcome {
    on_each_engine(async |context| {
        // No text in any encoding, since a file may be of any kind.
        let content = vec![0x00, 0xff, 0xfe, 0x0a];
        reads_back(&context, ImportRun {}).await?;
        reads_back(&context, ImportProgress { stage: "coming_in".into(), brought_in: 15, planned: 40 }).await?;
        reads_back(&context, ExportRun {}).await?;
        reads_back(&context, ExportedIn { exported_in: Ref::new(entity(5)) }).await?;
        reads_back(&context, File { file: ContentRef::to(&content) }).await?;
        reads_back(&context, FileContent { file_content: content }).await?;
        reads_back(&context, FileContent { file_content: Vec::new() }).await?;
        reads_back(&context, FileFormat { file_format: "timesheet_csv".into() }).await
    })
    .await
}

#[tokio::test]
async fn what_a_record_says_of_its_times_its_marks_and_what_it_points_at_reads_back() -> Outcome {
    on_each_engine(async |context| {
        reads_back(&context, Capture { capture: "typed".into() }).await?;
        reads_back(&context, Span { started: at(0), ended: Some(at(90)) }).await?;
        reads_back(&context, Span { started: at(0), ended: None }).await?;
        reads_back(&context, TimeZone { time_zone: "Pacific/Auckland".into() }).await?;

        reads_back(&context, Color { color: Some("#2f6f4f".into()) }).await?;
        reads_back(&context, Color { color: None }).await?;
        reads_back(&context, Template {}).await?;

        reads_back(&context, About { about: Some(entity(6)) }).await?;
        reads_back(&context, About { about: None }).await?;
        reads_back(&context, PerformedBy { performed_by: worker() }).await?;
        reads_back(&context, Replaces { replaces: entity(7) }).await
    })
    .await
}

#[tokio::test]
async fn a_time_entry_a_project_and_a_space_read_back() -> Outcome {
    on_each_engine(async |context| {
        reads_back(&context, TimeEntry {}).await?;
        reads_back(&context, Project {}).await?;
        reads_back(&context, Space {}).await
    })
    .await
}
