//! Row collections reject lost identities, mixed device kinds and ordering that changes meaning.

use super::*;
use koinon_commons::{
    catalog::{Catalog, CatalogError, PrinterFingerprint},
    devices::{DeviceListing, DeviceListingError},
};

#[test]
fn every_device_and_station_requires_a_unique_id() {
    let listing = DeviceListing {};
    for record in [message(printer()), message(station_itself())] {
        assert!(matches!(listing.validate(&[record]), Err(DeviceListingError::MissingId)));
    }
    let devices = [message((printer_record(), printer())), message((printer_record(), (scale(), Scale {})))];
    assert!(matches!(listing.validate(&devices), Err(DeviceListingError::RepeatedId(id)) if id == printer_record()));
}

#[test]
fn a_device_has_exactly_one_kind_and_only_a_printer_has_media() {
    let listing = DeviceListing {};
    let (device, printer, media) = printer();
    for record in [message((printer_record(), device.clone())), message((printer_record(), (device.clone(), printer.clone(), Scale {})))] {
        assert!(matches!(listing.validate(&[record]), Err(DeviceListingError::DeviceKind(id)) if id == printer_record()));
    }
    let scale_with_stock = message((scale_record(), (scale(), Scale {}, media)));
    assert!(matches!(listing.validate(&[scale_with_stock]), Err(DeviceListingError::ScaleMedia(id)) if id == scale_record()));
    let mixed = message((station_record(), (station_itself(), device, printer)));
    assert!(matches!(listing.validate(&[mixed]), Err(DeviceListingError::MixedStation(id)) if id == station_record()));
}

#[test]
fn all_devices_must_name_the_same_station() {
    let listing = DeviceListing {};
    let other = message((entity(90), station_itself()));
    let mut other_scale = scale();
    other_scale.station = Ref::new(entity(90));
    for record in [other.clone(), message((scale_record(), (other_scale, Scale {})))] {
        assert!(matches!(listing.validate(&[message((printer_record(), printer())), record]), Err(DeviceListingError::DifferentStations)));
    }
    let station = message((station_record(), station_itself()));
    assert!(matches!(listing.validate(&[station, other]), Err(DeviceListingError::MultipleStations)));
}

#[test]
fn only_pairing_requires_the_station() -> Outcome {
    let listing = DeviceListing {};
    let mut entities = vec![message((printer_record(), printer())), message((scale_record(), (scale(), Scale {})))];
    listing.validate(&entities)?;
    assert!(matches!(listing.validate_claim(&entities), Err(DeviceListingError::MissingStation)));
    entities.push(message((station_record(), station_itself())));
    listing.validate_claim(&entities)?;
    entities.reverse();
    listing.validate_claim(&entities)?;
    listing.validate(&[])?;
    assert!(matches!(listing.validate_claim(&[]), Err(DeviceListingError::MissingStation)));
    Ok(())
}

fn fingerprint() -> PrinterFingerprint {
    PrinterFingerprint {
        driver: "Zebra".into(),
        document_formats: MimeTypes::new(vec![MimeType::new("application/x-zpl2").unwrap()]).unwrap(),
    }
}

#[test]
fn catalog_accepts_anonymous_stock_and_rejects_repeated_ids() -> Outcome {
    let catalog = Catalog {};
    let media = stock("4x6", 101.6, Some(152.4));
    catalog.validate(&[message(media.clone()), message(fingerprint())])?;
    let duplicate = [message((entity(60), media.clone())), message((entity(60), fingerprint()))];
    assert!(matches!(catalog.validate(&duplicate), Err(CatalogError::RepeatedId(_))));
    for entry in [message((media, fingerprint())), message(scale())] {
        assert!(matches!(catalog.validate(&[entry]), Err(CatalogError::RowKind(1))));
    }
    Ok(())
}

#[test]
fn stock_cannot_follow_a_printer_fingerprint() {
    let items = [message(fingerprint()), message(stock("4x6", 101.6, Some(152.4)))];
    assert!(matches!(Catalog {}.validate(&items), Err(CatalogError::StockAfterFingerprint(2))));
}

#[test]
fn unknown_mandatory_components_in_collections_are_reported() {
    let (device, printer, media) = printer();
    let record = message((printer_record(), (device, printer, media, DoPrint {})));
    assert!(matches!(DeviceListing {}.validate(&[record]), Err(DeviceListingError::Read(ReadError::NotUnderstood(_)))));
    let item = message((fingerprint(), DoPrint {}));
    assert!(matches!(Catalog {}.validate(&[item]), Err(CatalogError::Read(ReadError::NotUnderstood(_)))));
}

#[test]
fn media_requires_positive_sides_and_accepts_continuous_stock() -> Outcome {
    let listing = DeviceListing {};
    let catalog = Catalog {};
    for media in [stock("zero width", 0.0, Some(152.4)), stock("zero height", 101.6, Some(0.0))] {
        let (device, printer, _) = printer();
        let record = message((printer_record(), (device, printer, media.clone())));
        assert!(matches!(listing.validate(&[record]), Err(DeviceListingError::InvalidMedia(id)) if id == printer_record()));
        assert!(matches!(catalog.validate(&[message(media)]), Err(CatalogError::InvalidMedia(1))));
    }
    let (device, printer, _) = printer();
    let continuous = stock("continuous", 101.6, None);
    listing.validate(&[message((printer_record(), (device, printer, continuous.clone())))])?;
    catalog.validate(&[message(continuous)])?;
    Ok(())
}
