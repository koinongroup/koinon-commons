use super::*;
use ankurah::{core::storage::StorageEngine, policy::DEFAULT_CONTEXT, BaseComponent, ComponentId, Node, PermissiveAgent, View};
use ankurah_commons::{
    authority::Grant,
    identity::{KeyOwnership, Principal, PrincipalKind},
    property::{Identity, RefList},
};
use ankurah_storage_sled::SledStorageEngine;
use ankurah_storage_sqlite::SqliteStorageEngine;
use std::sync::Arc;

async fn install<SE: StorageEngine + Send + Sync + 'static>(engine: SE) -> Outcome {
    let node = Node::new_durable(Arc::new(engine), PermissiveAgent::new());

    node.wait_ready().await?;
    let context = node.context_async(DEFAULT_CONTEXT).await?;
    let transaction = context.begin();
    let (application, _, _) = transaction
        .create(&(
            Principal { kind: PrincipalKind::Application, handle: "pylon".into(), display_name: "Pack bench 3".into() },
            station_itself(),
            KeyOwnership { key: Identity::Ed25519(*key(2).as_bytes()) },
        ))
        .await?;
    let station_id = application.id();
    transaction.commit().await?;
    let (mut device, printer, media) = printer();
    device.station = Ref::new(station_id);
    let transaction = context.begin();
    let (created, _, _) = transaction.create(&(device, printer, media.clone())).await?;
    transaction
        .create(&Grant {
            grantor: Ref::new(station_id),
            grantee: Ref::new(entity(30)),
            parent: None,
            may_delegate: false,
            permissions: RefList(vec![component_id::<DoPrint>()]),
            targets: RefList(vec![created.id()]),
        })
        .await?;
    transaction.commit().await?;
    let station_rows = context.fetch::<(Principal, KeyOwnership, Station)>("true").await?;
    assert_eq!(station_rows.len(), 1);
    assert_eq!(station_rows[0].0.id(), station_id);
    assert_eq!(station_rows[0].1.key()?, Identity::Ed25519(*key(2).as_bytes()));
    let rows = context.fetch::<(Device, Printer, Media)>("true").await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(Media::descriptor().label, "org.koinon.commons.devices.media");
    assert_eq!(context.resolve_model_id::<Media>().await?, ComponentId::EntityId(component_id::<Media>()));
    assert_eq!(rows[0].2.to_model()?, media);
    assert_eq!(rows[0].2.width()?.meters(), 0.1016);
    assert_eq!(rows[0].2.height()?.unwrap().meters(), 0.1524);
    let grants = context.fetch::<Grant>("true").await?;
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].grantor()?.id()?, station_id);
    Ok(())
}

#[tokio::test]
async fn composed_devices_and_grants_install_their_definitions_without_seed_lists() -> Outcome {
    install(SledStorageEngine::new_test()?).await?;
    install(SqliteStorageEngine::open_in_memory().await?).await
}
