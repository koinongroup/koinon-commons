//! The components for worked time, what it is billed to, and the files that records come from and go
//! to, as a node keeps them on each storage engine.
//!
//! What a kind of record always carries goes into it in one step, and a query over those components
//! names their properties alone, which it could not if two of them gave a property one name.

mod billing;
mod files;
mod installation;
mod projects;
mod reading_back;
mod time;

use std::{error::Error, sync::Arc};

use ankurah::{
    component::Components, policy::DEFAULT_CONTEXT, property::Ref, storage::StorageEngine, Context, EntityId, Node, PermissiveAgent,
};
use ankurah_commons::{
    identity::Principal,
    property::Timestamp,
    records::{Created, Ownership},
    scopes::{Scope, ScopeMember},
};
use ankurah_storage_sled::SledStorageEngine;
use ankurah_storage_sqlite::SqliteStorageEngine;
use koinon_commons::{
    billing::{Billable, Client},
    records::{Capture, PerformedBy, Span, TimeZone},
    work::TimeEntry,
};

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

/// Runs `scenario` on the empty records of a node over sled, and again over SQLite.
async fn on_each_engine(scenario: impl AsyncFn(Context) -> Outcome) -> Outcome {
    scenario(records_on(SledStorageEngine::new_test()?).await?).await?;
    scenario(records_on(SqliteStorageEngine::open_in_memory().await?).await?).await
}

async fn records_on(engine: impl StorageEngine + 'static) -> Outcome<Context> {
    let node = Node::new_durable(Arc::new(engine), PermissiveAgent::new());
    Ok(node.context_async(DEFAULT_CONTEXT).await?)
}

/// Makes a record that carries `components`, all in one step.
async fn make<C: Components>(context: &Context, components: C) -> Outcome {
    let transaction = context.begin();
    transaction.create(&components).await?;
    Ok(transaction.commit().await?)
}

/// The components that every entry of worked time carries.
type WorkedEntry = (TimeEntry, PerformedBy, Span, TimeZone, Capture, ScopeMember, Ownership, Billable, Created);

/// The worker's time on the project from `started`, which runs while it has no end.
fn worked(started: Timestamp, ended: Option<Timestamp>) -> WorkedEntry {
    (
        TimeEntry {},
        PerformedBy { performed_by: worker() },
        Span { started, ended },
        TimeZone { time_zone: "Pacific/Auckland".into() },
        Capture { capture: "timer".into() },
        ScopeMember { scope: project() },
        owned(),
        Billable { billable: true },
        created(),
    )
}

/// Makes the entry that [`worked`] gives, and says which it is.
async fn make_entry(context: &Context, started: Timestamp, ended: Option<Timestamp>) -> Outcome<EntityId> {
    let transaction = context.begin();
    let entry = transaction.create(&worked(started, ended)).await?.0.id();
    transaction.commit().await?;
    Ok(entry)
}

/// What a space and everything in it carries.
fn owned() -> Ownership {
    Ownership { owner: owner() }
}

fn created() -> Created {
    Created { created: at(0), by: worker() }
}

/// The moment `minutes` after one that every scenario counts from.
fn at(minutes: i64) -> Timestamp {
    Timestamp::from_unix_millis(1_800_000_000_000 + minutes * 60_000)
}

/// A record that is only pointed at, so that no node need hold it.
fn entity(byte: u8) -> EntityId {
    EntityId::from_bytes([byte; 32])
}

fn worker() -> Ref<Principal> {
    Ref::new(entity(1))
}

/// The principal for whom the worker works.
fn owner() -> Ref<Principal> {
    Ref::new(entity(8))
}

/// The owner's space.
fn space() -> Ref<Scope> {
    Ref::new(entity(2))
}

/// A project in that space.
fn project() -> Ref<Scope> {
    Ref::new(entity(3))
}

/// A client whom that space bills.
fn client() -> Ref<Client> {
    Ref::new(entity(4))
}
