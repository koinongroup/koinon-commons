//! Whom a space bills, what it knows of billing them, and at what price.

use ankurah_commons::records::{Note, Title};
use koinon_commons::{
    billing::{AccountingName, BillingDetails, ForClient, HourlyRate, PaymentTerms},
    identity::EmailAddress,
    records::About,
    work::Project,
};

use crate::*;

#[tokio::test]
async fn a_client_belongs_to_the_space_that_bills_it() -> Outcome {
    on_each_engine(async |context| {
        make(&context, (Client {}, Title { title: "A client".into() }, ScopeMember { scope: space() }, owned(), created())).await?;
        let selection = ("title = 'A client' AND scope = ? AND owner = ? AND by = ?", space(), owner(), worker());
        assert_eq!(context.fetch::<(Client, Title, ScopeMember, Ownership, Created)>(selection).await?.len(), 1);
        Ok(())
    })
    .await
}

// Each is made with the client or the project, also while nothing is known.
#[tokio::test]
async fn the_billing_details_of_a_client_and_of_a_project_are_found_by_what_they_are_about() -> Outcome {
    on_each_engine(async |context| {
        let transaction = context.begin();
        let client = (Client {}, Title { title: "A client".into() }, ScopeMember { scope: space() }, owned(), created());
        let client = transaction.create(&client).await?.0.id();
        let project = (Project {}, Scope {}, Title { title: "A project".into() }, owned(), created());
        let project = transaction.create(&project).await?.0.id();
        let mut made = Vec::new();
        for billed in [client, project] {
            let details = (BillingDetails {}, About { about: Some(billed) }, ScopeMember { scope: space() }, owned(), created());
            made.push((billed, transaction.create(&details).await?.0.id()));
        }
        transaction.commit().await?;

        for (billed, details) in made {
            let selection = ("about = ? AND scope = ? AND owner = ? AND by = ?", billed, space(), owner(), worker());
            let found = context.fetch::<(BillingDetails, About, ScopeMember, Ownership, Created)>(selection).await?;
            assert_eq!(found.iter().map(|(found, ..)| found.id()).collect::<Vec<_>>(), [details]);
        }
        Ok(())
    })
    .await
}

#[tokio::test]
async fn billing_details_can_lose_the_name_in_the_books_the_address_the_terms_and_the_note() -> Outcome {
    type OfAClient = (BillingDetails, About, AccountingName, EmailAddress, PaymentTerms, Note);
    on_each_engine(async |context| {
        let about = About { about: Some(client().id()?) };
        let in_the_books = AccountingName { accounting_name: Some("Client 1".into()) };
        let address = EmailAddress { email_address: Some("accounts@example.com".into()) };
        let (terms, note) = (PaymentTerms { payment_terms: Some(30) }, Note { note: Some("One invoice a month".into()) });
        make(&context, (BillingDetails {}, about, in_the_books, address, terms, note)).await?;
        let with = "accounting_name = 'Client 1' AND email_address = 'accounts@example.com' AND payment_terms = 30 \
                    AND note = 'One invoice a month'";
        let found = context.fetch::<OfAClient>(with).await?;
        assert_eq!(found.len(), 1);

        let transaction = context.begin();
        found[0].2.edit(&transaction)?.accounting_name()?.set(&None)?;
        found[0].3.edit(&transaction)?.email_address()?.set(&None)?;
        found[0].4.edit(&transaction)?.payment_terms()?.set(&None)?;
        found[0].5.edit(&transaction)?.note()?.set(&None)?;
        transaction.commit().await?;
        let without = "accounting_name IS NULL AND email_address IS NULL AND payment_terms IS NULL AND note IS NULL";
        assert_eq!(context.fetch::<OfAClient>(without).await?.len(), 1);
        assert!(context.fetch::<OfAClient>(with).await?.is_empty());
        Ok(())
    })
    .await
}

#[tokio::test]
async fn a_project_is_found_by_the_client_it_is_for_and_not_once_it_is_for_none() -> Outcome {
    on_each_engine(async |context| {
        let title = Title { title: "A project".into() };
        make(&context, (Project {}, Scope {}, title, owned(), created(), ForClient { client: Some(client()) })).await?;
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
        make(&context, (price, created(), Span { started: at(0), ended: None }, ScopeMember { scope: project() }, owned())).await?;
        let holding_at = async |minutes: i64| {
            let selection = "amount = 100 AND currency = 'XTS' AND started <= ? AND ended IS NULL AND scope = ? AND owner = ? AND by = ?";
            let selection = (selection, at(minutes).unix_millis(), project(), owner(), worker());
            context.fetch::<(HourlyRate, Created, Span, ScopeMember, Ownership)>(selection).await.map(|found| found.len())
        };
        assert_eq!((holding_at(-1).await?, holding_at(0).await?, holding_at(60).await?), (0, 1, 1));
        Ok(())
    })
    .await
}
