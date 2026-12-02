use ankurah::Component;
use ankurah::EntityId;
use ankurah_commons::envelope::{DecodeError, DecodedRows, EntityRows, EnvelopeComponent, Limits, ReadError};

/// The devices a station lists, and the station itself: the answer to a `DoListDevices`, and to a
/// computer's `InvitationClaim`. A row for each device, under the device's entity id, holds
/// `Device` with `Printer`, and with `Media` once someone has said what the printer is loaded
/// with, or `Device` with `Scale`; a row under the station's own entity id holds its `Station`,
/// which each `Device` names. The station row is optional in a device listing and required in
/// an invitation claim. Every listed device belongs to that same station.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "device_listing.evpack")]
#[component(no_ffi)]
pub struct DeviceListing {
    /// A row for each device listed, and one for the station, in the order the station gives.
    #[active_type(LWW)]
    pub entries: EntityRows,
}

impl DeviceListing {
    /// Reads one station's devices, checking that every row names a record, that a device has
    /// exactly one kind, and that all devices refer to the same station. The returned rows keep
    /// their order and components for the caller's own tuple reads.
    pub fn read(&self, limits: &Limits) -> Result<DecodedRows, DeviceListingError> {
        use super::{Device, Media, Printer, Scale, Station};
        let rows = self.entries.decode(limits)?;
        let mut ids = std::collections::HashSet::new();
        let mut station = None;
        let mut devices_station = None;
        for row in rows.iter() {
            let id = row.entity_id().ok_or(DeviceListingError::MissingId)?;
            if !ids.insert(id) {
                return Err(DeviceListingError::RepeatedId(id));
            }
            if row.has::<Station>() {
                if row.has::<Device>() || row.has::<Printer>() || row.has::<Scale>() || row.has::<Media>() {
                    return Err(DeviceListingError::MixedStation(id));
                }
                row.get::<Station>()?;
                if station.replace(id).is_some() {
                    return Err(DeviceListingError::MultipleStations);
                }
            } else {
                let (device, printer, scale, media) = row.get::<(Device, Option<Printer>, Option<Scale>, Option<Media>)>()?;
                if printer.is_some() == scale.is_some() {
                    return Err(DeviceListingError::DeviceKind(id));
                }
                if media.is_some() && printer.is_none() {
                    return Err(DeviceListingError::ScaleMedia(id));
                }
                if media.is_some_and(|media| media.width.meters() <= 0.0 || media.height.is_some_and(|height| height.meters() <= 0.0)) {
                    return Err(DeviceListingError::InvalidMedia(id));
                }
                let owner = device.station.id();
                if devices_station.replace(owner).is_some_and(|previous| previous != owner) {
                    return Err(DeviceListingError::DifferentStations);
                }
            }
        }
        if station.zip(devices_station).is_some_and(|(listed, named)| listed != named) {
            return Err(DeviceListingError::DifferentStations);
        }
        Ok(rows)
    }

    /// Reads the answer to an invitation claim, which must identify the station itself even
    /// when the invitation offers no device.
    pub fn read_claim(&self, limits: &Limits) -> Result<DecodedRows, DeviceListingError> {
        let rows = self.read(limits)?;
        if !rows.iter().any(|row| row.has::<super::Station>()) {
            return Err(DeviceListingError::MissingStation);
        }
        Ok(rows)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DeviceListingError {
    #[error(transparent)]
    Decode(#[from] DecodeError),
    #[error(transparent)]
    Read(#[from] ReadError),
    #[error("a device listing row has no entity id")]
    MissingId,
    #[error("the device listing repeats record {0}")]
    RepeatedId(EntityId),
    #[error("station record {0} also carries device components")]
    MixedStation(EntityId),
    #[error("the device listing names more than one station")]
    MultipleStations,
    #[error("device {0} must be a printer or a scale, and cannot be both")]
    DeviceKind(EntityId),
    #[error("scale {0} carries printer media")]
    ScaleMedia(EntityId),
    #[error("printer {0} media must have positive width and, for fixed stock, positive height")]
    InvalidMedia(EntityId),
    #[error("the device listing's records do not name the same station")]
    DifferentStations,
    #[error("the answer to an invitation claim lacks its station record")]
    MissingStation,
}
