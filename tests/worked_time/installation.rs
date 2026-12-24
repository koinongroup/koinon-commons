//! First use of each component, on a node that holds no definition of it.
//!
//! The compiler checks the names of a mint's properties, and which of them an entity may lack, against
//! the struct that names the mint. It does not check that the mint is the component's own, which a
//! component without properties would not show, nor a property's backend and value type: a node
//! compares those when the component is first used, and refuses a mismatch.

use std::path::Path;

use ankurah::Component;
use koinon_commons::{billing::*, identity::*, records::*, work::*};

use crate::*;

/// Uses `C` for the first time on `node`, which must then hold it under `label`, by the ids of its mint.
async fn installs_on_first_use<C: Component>(node: &Node<impl StorageEngine + 'static, PermissiveAgent>, label: &str) -> Outcome {
    assert!(node.catalog.model_by_label(label)?.is_none(), "{label} is held before its first use");
    let context = node.context_async(DEFAULT_CONTEXT).await?;
    assert!(context.fetch::<C>("true").await?.is_empty());

    let declared = C::descriptor();
    let (id, held) = node.catalog.model_by_label(label)?.ok_or_else(|| format!("{label} is not held after its first use"))?;
    assert_eq!((Some(id), held.name.as_str()), (declared.explicit_id, declared.name), "{label}");
    for property in declared.properties {
        let held = node.catalog.property_by_name(&id, property.name)?;
        assert_eq!(held.map(|(id, _)| id), property.explicit_id, "{label}, {}", property.name);
    }
    Ok(())
}

/// How many mints stand in `folder` and those within it.
fn mints(folder: &Path) -> Outcome<usize> {
    let mut found = 0;
    for entry in folder.read_dir()? {
        let path = entry?.path();
        found += if path.is_dir() { mints(&path)? } else { usize::from(path.extension().is_some_and(|extension| extension == "evpack")) };
    }
    Ok(found)
}

async fn installs_each_component(engine: impl StorageEngine + 'static) -> Outcome {
    let node = Node::new_durable(Arc::new(engine), PermissiveAgent::new());
    node.wait_ready().await?;

    installs_on_first_use::<AccountingName>(&node, "org.koinon.commons.billing.accounting_name").await?;
    installs_on_first_use::<Billable>(&node, "org.koinon.commons.billing.billable").await?;
    installs_on_first_use::<BillingDetails>(&node, "org.koinon.commons.billing.billing_details").await?;
    installs_on_first_use::<Client>(&node, "org.koinon.commons.billing.client").await?;
    installs_on_first_use::<ForClient>(&node, "org.koinon.commons.billing.for_client").await?;
    installs_on_first_use::<HourlyRate>(&node, "org.koinon.commons.billing.hourly_rate").await?;
    installs_on_first_use::<PaymentTerms>(&node, "org.koinon.commons.billing.payment_terms").await?;

    installs_on_first_use::<EmailAddress>(&node, "org.koinon.commons.identity.email_address").await?;

    installs_on_first_use::<ExportRun>(&node, "org.koinon.commons.records.export_run").await?;
    installs_on_first_use::<ExportedIn>(&node, "org.koinon.commons.records.exported_in").await?;
    installs_on_first_use::<File>(&node, "org.koinon.commons.records.file").await?;
    installs_on_first_use::<FileContent>(&node, "org.koinon.commons.records.file_content").await?;
    installs_on_first_use::<FileFormat>(&node, "org.koinon.commons.records.file_format").await?;
    installs_on_first_use::<ImportProgress>(&node, "org.koinon.commons.records.import_progress").await?;
    installs_on_first_use::<ImportRun>(&node, "org.koinon.commons.records.import_run").await?;
    installs_on_first_use::<Color>(&node, "org.koinon.commons.records.color").await?;
    installs_on_first_use::<Template>(&node, "org.koinon.commons.records.template").await?;
    installs_on_first_use::<About>(&node, "org.koinon.commons.records.about").await?;
    installs_on_first_use::<PerformedBy>(&node, "org.koinon.commons.records.performed_by").await?;
    installs_on_first_use::<Replaces>(&node, "org.koinon.commons.records.replaces").await?;
    installs_on_first_use::<Capture>(&node, "org.koinon.commons.records.capture").await?;
    installs_on_first_use::<Span>(&node, "org.koinon.commons.records.span").await?;
    installs_on_first_use::<TimeZone>(&node, "org.koinon.commons.records.time_zone").await?;

    installs_on_first_use::<Project>(&node, "org.koinon.commons.work.project").await?;
    installs_on_first_use::<TimeEntry>(&node, "org.koinon.commons.work.time_entry").await?;

    // A component added to these namespaces without being used above shows here.
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut minted = 0;
    for namespace in ["billing", "identity", "records", "work"] {
        minted += mints(&source.join(namespace))?;
    }
    assert_eq!(node.catalog.model_labels().len(), minted);
    Ok(())
}

#[tokio::test]
async fn first_use_installs_each_component_under_its_label_by_the_ids_of_its_mint() -> Outcome {
    installs_each_component(SledStorageEngine::new_test()?).await?;
    installs_each_component(SqliteStorageEngine::open_in_memory().await?).await
}
