use super::*;
use ankurah::{
    core::storage::StorageEngine, entity::LocalTrxEntity, model::Mutable, policy::DEFAULT_CONTEXT, Context, Model, Node, PermissiveAgent,
    View,
};
use ankurah_commons::{
    authority::{Grant, GrantView},
    identity::{KeyOwnership, KeyOwnershipView, Principal, PrincipalKind, PrincipalView},
    property::{Identity, RefList},
};
use ankurah_storage_sled::SledStorageEngine;
use ankurah_storage_sqlite::SqliteStorageEngine;
use koinon_commons::devices::{DeviceView, MediaView, PrinterView, StationView};
use std::sync::Arc;

async fn stage<M: Model>(context: &Context, entity: &LocalTrxEntity, component: &M) {
    let model = context.resolve_model_id::<M>().await.unwrap();
    component.initialize_new_entity(entity, model, entity.system_epoch()).unwrap();
}

async fn install<SE: StorageEngine + Send + Sync + 'static>(engine: SE) -> Outcome {
    let node = Node::new_durable(Arc::new(engine), PermissiveAgent::new());
    node.system.create().await?;
    node.wait_ready().await?;
    let context = node.context_async(DEFAULT_CONTEXT).await?;
    let transaction = context.begin();
    let application = transaction
        .create(&Principal { kind: PrincipalKind::Application, handle: "pylon".into(), display_name: "Pack bench 3".into() })
        .await?;
    let station_id = application.id();
    stage(&context, application.entity(), &station_itself()).await;
    stage(&context, application.entity(), &KeyOwnership { key: Identity::Ed25519(*key(2).as_bytes()) }).await;
    transaction.commit().await?;
    let (mut device, printer, media) = printer();
    device.station = Ref::new(station_id);
    let transaction = context.begin();
    let created = transaction.create(&device).await?;
    stage(&context, created.entity(), &printer).await;
    stage(&context, created.entity(), &media).await;
    transaction
        .create(&Grant {
            grantor: Ref::new(station_id),
            grantee: Ref::new(entity(30)),
            parent: None,
            may_delegate: false,
            permissions: RefList(vec![DoPrint::id()]),
            targets: RefList(vec![created.id()]),
        })
        .await?;
    transaction.commit().await?;
    let station_rows = context.fetch::<(PrincipalView, KeyOwnershipView, StationView)>("true").await?;
    assert_eq!(station_rows.len(), 1);
    assert_eq!(station_rows[0].0.id(), station_id);
    assert_eq!(station_rows[0].1.key()?, Identity::Ed25519(*key(2).as_bytes()));
    let rows = context.fetch::<(DeviceView, PrinterView, MediaView)>("true").await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].2.to_model()?, media);
    assert_eq!(rows[0].2.width()?.meters(), 0.1016);
    assert_eq!(rows[0].2.height()?.unwrap().meters(), 0.1524);
    let grants = context.fetch::<GrantView>("true").await?;
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].grantor()?.id(), station_id);
    Ok(())
}

#[tokio::test]
async fn composed_devices_and_grants_install_their_definitions_without_seed_lists() -> Outcome {
    install(SledStorageEngine::new_test()?).await?;
    install(SqliteStorageEngine::open_in_memory().await?).await
}

#[test]
fn metre_media_has_a_new_identity_from_legacy_millimetre_media() {
    let legacy = EntityId::from_base64("EJ_qLii0tXiKK-WbYNpqjl_vvCTVdMMrX8bJ7DyWzm0").unwrap();
    assert_ne!(Media::id(), legacy);
    assert_eq!(Media::descriptor().label, "org.koinon.commons.devices.media");
}
