//! Row collections reject lost identities, mixed device kinds and ordering that changes meaning.

use super::*;
use ankurah_commons::envelope::ComponentTuple;
use koinon_commons::{
    catalog::{Catalog, CatalogError, PrinterFingerprint},
    devices::{DeviceListing, DeviceListingError},
};

fn listing<C: ComponentTuple>(id: Option<EntityId>, components: C) -> DeviceListing {
    let mut rows = EntityRows::builder();
    rows.push(id, components).unwrap();
    DeviceListing { entries: rows.build() }
}

#[test]
fn every_device_and_station_row_requires_an_id_and_ids_are_unique() -> Outcome {
    for listing in [listing(None, printer()), listing(None, station_itself())] {
        assert!(matches!(listing.read(&Limits::default()), Err(DeviceListingError::MissingId)));
    }
    let mut rows = EntityRows::builder();
    rows.push(Some(printer_record()), printer())?;
    rows.push(Some(printer_record()), (scale(), Scale {}))?;
    let duplicate = DeviceListing { entries: rows.build() };
    assert!(matches!(duplicate.read(&Limits::default()), Err(DeviceListingError::RepeatedId(id)) if id == printer_record()));
    Ok(())
}

#[test]
fn a_device_has_exactly_one_kind_and_only_a_printer_has_media() -> Outcome {
    let (device, printer, media) = printer();
    for listing in
        [listing(Some(printer_record()), device.clone()), listing(Some(printer_record()), (device.clone(), printer.clone(), Scale {}))]
    {
        assert!(matches!(listing.read(&Limits::default()), Err(DeviceListingError::DeviceKind(id)) if id == printer_record()));
    }
    let scale_with_stock = listing(Some(scale_record()), (scale(), Scale {}, media));
    assert!(matches!(scale_with_stock.read(&Limits::default()), Err(DeviceListingError::ScaleMedia(id)) if id == scale_record()));
    let mixed = listing(Some(station_record()), (station_itself(), device, printer));
    assert!(matches!(mixed.read(&Limits::default()), Err(DeviceListingError::MixedStation(id)) if id == station_record()));
    Ok(())
}

#[test]
fn all_devices_must_name_the_same_station_and_match_its_row_when_present() -> Outcome {
    for include_station in [false, true] {
        let mut rows = EntityRows::builder();
        if include_station {
            rows.push(Some(entity(90)), station_itself())?;
        }
        rows.push(Some(printer_record()), printer())?;
        let mut other_scale = scale();
        if !include_station {
            other_scale.station = Ref::new(entity(90));
        }
        rows.push(Some(scale_record()), (other_scale, Scale {}))?;
        let listing = DeviceListing { entries: rows.build() };
        assert!(matches!(listing.read(&Limits::default()), Err(DeviceListingError::DifferentStations)));
    }
    let mut rows = EntityRows::builder();
    rows.push(Some(station_record()), station_itself())?;
    rows.push(Some(entity(90)), station_itself())?;
    assert!(matches!(DeviceListing { entries: rows.build() }.read(&Limits::default()), Err(DeviceListingError::MultipleStations)));
    Ok(())
}

#[test]
fn only_a_claim_requires_the_station_row_and_its_position_does_not_matter() -> Outcome {
    let no_station = listing(Some(printer_record()), printer());
    assert!(no_station.read(&Limits::default()).is_ok());
    assert!(matches!(no_station.read_claim(&Limits::default()), Err(DeviceListingError::MissingStation)));
    for station_first in [false, true] {
        let mut rows = EntityRows::builder();
        if station_first {
            rows.push(Some(station_record()), station_itself())?;
        }
        rows.push(Some(printer_record()), printer())?;
        rows.push(Some(scale_record()), (scale(), Scale {}))?;
        if !station_first {
            rows.push(Some(station_record()), station_itself())?;
        }
        assert_eq!(DeviceListing { entries: rows.build() }.read_claim(&Limits::default())?.iter().count(), 3);
    }
    let empty = DeviceListing { entries: EntityRows::builder().build() };
    assert_eq!(empty.read(&Limits::default())?.iter().count(), 0);
    assert!(matches!(empty.read_claim(&Limits::default()), Err(DeviceListingError::MissingStation)));
    Ok(())
}

fn fingerprint() -> PrinterFingerprint {
    PrinterFingerprint {
        driver: "Zebra".into(),
        document_formats: MimeTypes::new(vec![MimeType::new("application/x-zpl2").unwrap()]).unwrap(),
    }
}

fn catalog<C: ComponentTuple>(id: Option<EntityId>, components: C) -> Catalog {
    let mut rows = EntityRows::builder();
    rows.push(id, components).unwrap();
    Catalog { entries: rows.build() }
}

#[test]
fn catalog_rows_require_distinct_ids_and_exactly_one_kind() -> Outcome {
    let media = stock("4x6", 101.6, Some(152.4));
    for catalog in [catalog(None, media.clone()), catalog(None, fingerprint())] {
        assert!(matches!(catalog.read(&Limits::default()), Err(CatalogError::MissingId)));
    }
    let mut duplicate = EntityRows::builder();
    duplicate.push(Some(entity(60)), media.clone())?;
    duplicate.push(Some(entity(60)), fingerprint())?;
    assert!(matches!(Catalog { entries: duplicate.build() }.read(&Limits::default()), Err(CatalogError::RepeatedId(_))));
    for catalog in [catalog(Some(entity(60)), (media, fingerprint())), catalog(Some(entity(60)), scale())] {
        assert!(matches!(catalog.read(&Limits::default()), Err(CatalogError::RowKind(_))));
    }
    Ok(())
}

#[test]
fn stock_cannot_follow_a_printer_fingerprint() -> Outcome {
    let mut rows = EntityRows::builder();
    rows.push(Some(entity(60)), fingerprint())?;
    rows.push(Some(entity(61)), stock("4x6", 101.6, Some(152.4)))?;
    assert!(
        matches!(Catalog { entries: rows.build() }.read(&Limits::default()), Err(CatalogError::StockAfterFingerprint(id)) if id == entity(61))
    );
    Ok(())
}

#[test]
fn unknown_mandatory_components_in_collection_rows_are_not_lost() -> Outcome {
    let (device, printer, media) = printer();
    let listing = listing(Some(printer_record()), (device, printer, media, DoPrint {}));
    assert!(matches!(listing.read(&Limits::default()), Err(DeviceListingError::Read(ReadError::NotUnderstood { .. }))));
    let catalog = catalog(Some(entity(60)), (fingerprint(), DoPrint {}));
    assert!(matches!(catalog.read(&Limits::default()), Err(CatalogError::Read(ReadError::NotUnderstood { .. }))));
    Ok(())
}

#[test]
fn a_device_listing_requires_positive_media_sides_and_accepts_continuous_stock() {
    for media in [stock("zero width", 0.0, Some(152.4)), stock("zero height", 101.6, Some(0.0))] {
        let (device, printer, _) = printer();
        let listing = listing(Some(printer_record()), (device, printer, media));
        assert!(matches!(listing.read(&Limits::default()), Err(DeviceListingError::InvalidMedia(id)) if id == printer_record()));
    }
    let (device, printer, _) = printer();
    let continuous = listing(Some(printer_record()), (device, printer, stock("continuous", 101.6, None)));
    assert!(continuous.read(&Limits::default()).is_ok());
}

#[test]
fn a_catalog_requires_positive_media_sides_and_accepts_continuous_stock() {
    for media in [stock("zero width", 0.0, Some(152.4)), stock("zero height", 101.6, Some(0.0))] {
        let catalog = catalog(Some(entity(60)), media);
        assert!(matches!(catalog.read(&Limits::default()), Err(CatalogError::InvalidMedia(id)) if id == entity(60)));
    }
    assert!(catalog(Some(entity(60)), stock("continuous", 101.6, None)).read(&Limits::default()).is_ok());
}
