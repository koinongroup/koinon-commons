//! Shared components through Ankurah streams and local Ankurah storage.

mod graphs;
mod installation;
mod protocol;
mod request_shapes;

use ankurah::{property::Ref, EntityId};
use ankurah_commons::{
    property::ContentRef,
    property::{measure::Distance, Ulid},
    stream::{Error as ReadError, Reader, Writer},
};
use ed25519_dalek::SigningKey;
use koinon_commons::{
    devices::{Device, Media, Printer, Scale, Station},
    jobs::operations::{DoPrint, DoWeigh},
    mime_type::{MimeType, MimeTypes},
    name::Name,
    public_key::PublicKey,
    requests::{component_id, request_operation, Entry, RequestShapeError},
};
use std::error::Error;

type Outcome = Result<(), Box<dyn Error>>;
fn entity(byte: u8) -> EntityId {
    EntityId::from_bytes([byte; 32])
}
fn station_record() -> EntityId {
    entity(10)
}
fn printer_record() -> EntityId {
    entity(11)
}
fn scale_record() -> EntityId {
    entity(12)
}
fn key(seed: u8) -> PublicKey {
    PublicKey::from(SigningKey::from_bytes(&[seed; 32]).verifying_key())
}
fn station_itself() -> Station {
    Station { public_key: key(2), name: "Pack bench 3".into() }
}
fn stock(name: &str, width_mm: f64, height_mm: Option<f64>) -> Media {
    let side = |mm| Distance::from_meters(mm / 1000.0).unwrap();
    Media { name: name.into(), width: side(width_mm), height: height_mm.map(side) }
}
fn printer() -> (Device, Printer, Media) {
    (
        Device { station: Ref::new(station_record()), system_name: "Zebra_GK420d".into(), name: "Labels".into() },
        Printer {
            driver: "Zebra ZPL Label Printer".into(),
            document_formats: MimeTypes::new(vec![MimeType::new("application/vnd.cups-raw").unwrap()]).unwrap(),
        },
        stock("4x6", 101.6, Some(152.4)),
    )
}
fn scale() -> Device {
    Device { station: Ref::new(station_record()), system_name: "scale-1".into(), name: "Scale".into() }
}

fn message<K>(components: impl ankurah::stream::IntoEntity<K, Error = ReadError>) -> Entry {
    futures::executor::block_on(async {
        let writer = Writer::in_memory(&ankurah::stream::SigningKey::from_bytes(&[1; 32]));
        writer.insert_entry_point(components).await.unwrap();
        let bytes = writer.finish().await.unwrap();
        let (graph, tail) = Reader::new(bytes.as_slice()).read_all().await.unwrap();
        assert!(tail.is_empty());
        graph.entry_point().unwrap()
    })
}
