//! First use of each component, on a node that holds no definition of it, and the ids that each keeps.
//!
//! The compiler checks the names of a mint's properties, and which of them an entity may lack, against
//! the struct that names the mint. It does not check that the mint is the component's own, which a
//! component without properties would not show, nor a property's backend and value type: a node
//! compares those when the component is first used, and refuses a mismatch. Neither notices that a
//! component was minted a second time.

use std::{iter::once, path::Path};

use ankurah::{BaseComponent, Component};
use koinon_commons::{billing::*, identity::*, records::*, scopes::*, work::*};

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

/// How many components are minted in the namespaces that are tested here.
fn minted() -> Outcome<usize> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    ["billing", "identity", "records", "scopes", "work"].iter().map(|namespace| mints(&source.join(namespace))).sum()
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

    installs_on_first_use::<Space>(&node, "org.koinon.commons.scopes.space").await?;

    installs_on_first_use::<Project>(&node, "org.koinon.commons.work.project").await?;
    installs_on_first_use::<TimeEntry>(&node, "org.koinon.commons.work.time_entry").await?;

    // A component added to these namespaces without being used above shows here.
    assert_eq!(node.catalog.model_labels().len(), minted()?);
    Ok(())
}

#[tokio::test]
async fn first_use_installs_each_component_under_its_label_by_the_ids_of_its_mint() -> Outcome {
    installs_each_component(SledStorageEngine::new_test()?).await?;
    installs_each_component(SqliteStorageEngine::open_in_memory().await?).await
}

// Records name their components and properties by these ids. A component that is minted a second time
// gets others, though its label is the same, and no record from before carries it.
#[test]
fn each_component_and_each_of_its_properties_keeps_the_id_it_was_minted_with() -> Outcome {
    let kept: &[(_, &[&str])] = &[
        (AccountingName::descriptor(), &["sCbFB2d2zGEUBTWD-EAejBTijN0gvAffg7zttXzI0AI", "HH84GDhS-hHhedNiNpgAmuBUOpZWBy1hvTGsf5t-y9E"]),
        (Billable::descriptor(), &["H6QFs5FJ4_PaQk4r39BKaiKNBVADnG2qGtxjS1lOJNA", "g5dFw40HcIAWfPPlfYDT2p_o8Y2vAjxyVjuACsISKa8"]),
        (BillingDetails::descriptor(), &["IMqjEdKM1Jq90p6gdL8oJ3NLgzC8WYt6hav_S6GjVv8"]),
        (Client::descriptor(), &["DSke7XHfqPCbUc-UNO5qdWZ99XtIAuIyI9L9NNSyvSY"]),
        (ForClient::descriptor(), &["ZmGSnAw_9gtrFZxGai1iFqw3I_fco2A-OyEULt5XHs4", "j_DStMwOYb3w9HLlYjK_dYX4PiZZuU8jEK63YPFYf0s"]),
        (
            HourlyRate::descriptor(),
            &[
                "ckvOBrVDeYf9Z-rVxvwdZp81gIloFVzXPMnNVcGN2XI",
                "MXhrlqXz4NjRHMPSjF4h9WozxOd-Vc91BWjMiZKS_Mg",
                "1cuarw5STzzEOLkM9ns-4f5fboYQ-NEydmDvVcVnhsw",
            ],
        ),
        (PaymentTerms::descriptor(), &["hgv6T4SqH5b63hTPy51vwdvp2L1Jhypq6lqnYpbYRCs", "7TtzMYn-yOA1wPcX6LOIDDQnpiog21VjTYYTe8Wy0tY"]),
        (EmailAddress::descriptor(), &["sULBTjM8vhQhiwjEafB1vuonFDBpsEU3OQ1NqqUu4v4", "ySThC6oeS3gq_8KjORR6BllzYpQ4UCIqRf9n6ZB1CpA"]),
        (ExportRun::descriptor(), &["qKgizNRiuqVEyLiAZoXotm-YTBANUC0nTH_WQJQmp8U"]),
        (ExportedIn::descriptor(), &["ptSdwUwZ3TKZkXwkmwyNTL_eDTjxnjQB_wLrXkmaqMU", "7No08GWStpofEc011tDhVMBxeK9RxyGfjU8G6EQ9idk"]),
        (File::descriptor(), &["uE-KBfcBUKiPPIUhSCv32npkd9cH0GDWnnqnF29EYco", "TaUuA3364keTMBsDhPISQI4s2NdEOPTLSFf_RUxJsck"]),
        (FileContent::descriptor(), &["oQZ9BpYWeFexI4Hwq7sOsY-F3sYNjgsIRPIc1ytIVME", "s3-GRMCA_AfyChTTqlhKwqTGC27f6j65qFiFfifhKVg"]),
        (FileFormat::descriptor(), &["243JNRaJAHEoQpO7r-N51hFPdNt6XiOIHV_SQU4m1y8", "gyS_7qoxASvcYOTJqvDD83y4VXoZlXfaco0rrNBcpb4"]),
        (
            ImportProgress::descriptor(),
            &[
                "RbdSsVM1hshMqCyC12WQyOy5Hd3F7lR3NhmO4TvssTw",
                "uzy6pOUHoP-eNbHixRNLI3W2ebNbljascyQl18UPSAg",
                "6Hs5FWRa1hFQ66KhXj21qR3vRr_FP4-WeOcmrwL3zvY",
                "uS7yqOUsqUzqqByeiC4wpcBTLNq6ht6CVlM3KpVru6w",
            ],
        ),
        (ImportRun::descriptor(), &["_ra8K7JSSOzJ-wRyNvcCNgbAQF-oJG8yvXh2r1BRvFw"]),
        (Color::descriptor(), &["Lt6FkieDjxu_HkDdpt-lzdpc3QRl_rkmjLF9ognvbiI", "UAuYTdwmghoTpgvZxi_jddUoWHZWDiYNdrOG5OpCUEs"]),
        (Template::descriptor(), &["ezgVjv3WwTqkUB_iWumDy9qmHmB_Zoc-lFRj4MfLfSI"]),
        (About::descriptor(), &["tI2NW77Qf4wTOfK-HIwOP9pgCgzzTTtGmf495NVYeYI", "x3MbJ34Coe6Gj1DF5BsnC9fxr2zX1i6QiZ8YBXab8vw"]),
        (PerformedBy::descriptor(), &["rZq0Booi_FO1Upwb-i7bg4oXacs-jLpHvkYbRC5h0E4", "mWQECaUL2Kz23h1kERZRknMiJ0uAwrpe06Bk99fQqoc"]),
        (Replaces::descriptor(), &["F9-sCrvWAFLjiGkDauR6Kpx6pbklKXBKyMlDVGyoQrI", "vM4MbNLaLp-7qLepZ2m7vjyvVgFM2eiaZzXw9LG__5E"]),
        (Capture::descriptor(), &["JjcfKOrCp5B5epWlct69RKZ6qvlSdsMZ_JoNvqziADM", "PnHB4-QJJ3gu6Ol43gVWjdnzrRnjuXXyqpmXOlAzpPc"]),
        (
            Span::descriptor(),
            &[
                "Hu30XxXQOtH0IkWdq6GLZ0ml43E0QLlb6gPXqi26ptE",
                "bufUhGWe_58qwMlg4j-3v-6IF5yGifRzfcxyXiGZY40",
                "JQ2XBTUYYDjcfPs_h7dx8350YqTUAEoG2iNla1MwfC0",
            ],
        ),
        (TimeZone::descriptor(), &["24F8gC3fEUEDmpMhakJYgLmPTx5KfgtXRbkB_mgSaQQ", "rG_6CTmmgh8MuLzNeP6R9xvjUXcZvS7L4iBYMVqOjDM"]),
        (Space::descriptor(), &["dkSK1LVDPRSBjiweXQfd3X5jyswVFCwhkArl2_qfLsg"]),
        (Project::descriptor(), &["7Pj0UHunO9wAkK7gMxgsYhqUECaTLPlEnabJkUYZhsU"]),
        (TimeEntry::descriptor(), &["g34c1UCFYp2YICycuIYIbvBYI0ru5prh_at2CtB9m-s"]),
    ];
    for (component, ids) in kept {
        let of_its_properties = component.properties.iter().map(|property| property.explicit_id);
        let found: Vec<_> = once(component.explicit_id).chain(of_its_properties).flatten().map(|id| id.to_base64()).collect();
        assert_eq!(found, *ids, "{}", component.label);
    }
    // A component added to these namespaces without being listed above shows here.
    assert_eq!(kept.len(), minted()?);
    Ok(())
}
