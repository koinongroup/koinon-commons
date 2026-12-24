//! Whom a space bills, and at what price.

use ankurah_commons::records::Title;
use koinon_commons::{
    billing::{AccountingName, ForClient, HourlyRate, PaymentTerms},
    identity::EmailAddress,
    work::Project,
};

use crate::*;

#[tokio::test]
async fn a_client_belongs_to_the_space_that_bills_it() -> Outcome {
    on_each_engine(async |context| {
        make(&context, (Client {}, Title { title: "A client".into() }, ScopeMember { scope: space() }, created())).await?;
        let selection = ("title = 'A client' AND scope = ? AND by = ?", space(), worker());
        assert_eq!(context.fetch::<(Client, Title, ScopeMember, Created)>(selection).await?.len(), 1);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_client_can_lose_its_name_in_the_books_its_address_and_its_terms() -> Outcome {
    type OwnToTheClient = (Client, AccountingName, EmailAddress, PaymentTerms);
    on_each_engine(async |context| {
        let in_the_books = AccountingName { accounting_name: Some("Client 1".into()) };
        let address = EmailAddress { email_address: Some("accounts@example.com".into()) };
        make(&context, (Client {}, in_the_books, address, PaymentTerms { payment_terms: Some(30) })).await?;
        let with = "accounting_name = 'Client 1' AND email_address = 'accounts@example.com' AND payment_terms = 30";
        let found = context.fetch::<OwnToTheClient>(with).await?;
        assert_eq!(found.len(), 1);

        let transaction = context.begin();
        found[0].1.edit(&transaction)?.accounting_name()?.set(&None)?;
        found[0].2.edit(&transaction)?.email_address()?.set(&None)?;
        found[0].3.edit(&transaction)?.payment_terms()?.set(&None)?;
        transaction.commit().await?;
        let without = "accounting_name IS NULL AND email_address IS NULL AND payment_terms IS NULL";
        assert_eq!(context.fetch::<OwnToTheClient>(without).await?.len(), 1);
        assert!(context.fetch::<OwnToTheClient>(with).await?.is_empty());
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_project_is_found_by_the_client_it_is_for_and_not_once_it_is_for_none() -> Outcome {
    on_each_engine(async |context| {
        let title = Title { title: "A project".into() };
        make(&context, (Project {}, Scope {}, title, created(), ForClient { client: Some(client()) })).await?;
        let for_the_client = async || context.fetch::<(Project, ForClient)>(("client = ?", client())).await;
        let found = for_the_client().await?;
        assert_eq!(found.len(), 1);

        let transaction = context.begin();
        found[0].1.edit(&transaction)?.client()?.set(&None)?;
        transaction.commit().await?;
        assert!(for_the_client().await?.is_empty());
        assert_eq!(context.fetch::<(Project, ForClient)>("client IS NULL").await?.len(), 1);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_rate_prices_an_hour_of_a_scopes_work_from_a_moment_on() -> Outcome {
    on_each_engine(async |context| {
        // `XTS` is the code that ISO 4217 keeps for tests.
        let price = HourlyRate { amount: 100, currency: "XTS".into() };
        make(&context, (price, created(), Span { started: at(0), ended: None }, ScopeMember { scope: project() })).await?;
        let holding_at = async |minutes: i64| {
            let selection = "amount = 100 AND currency = 'XTS' AND started <= ? AND ended IS NULL AND scope = ? AND by = ?";
            let selection = (selection, at(minutes).unix_millis(), project(), worker());
            context.fetch::<(HourlyRate, Created, Span, ScopeMember)>(selection).await.map(|found| found.len())
        };
        assert_eq!((holding_at(-1).await?, holding_at(0).await?, holding_at(60).await?), (0, 1, 1));
        Ok(())
    })
    .await
}
