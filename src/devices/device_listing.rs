use crate::requests::Entry;
use ankurah::{stream::Error as ReadError, Component, EntityId};

/// Marks a response containing one station's devices. Each device has its
/// own ID and names its station. Pairing also includes that station in the graph.
#[derive(Component, Debug, Clone, PartialEq)]
#[component(mint = "device_listing.evpack", no_ffi)]
pub struct DeviceListing {}

impl DeviceListing {
    /// Check the entities accompanying the entry point before using the devices.
    pub fn validate(&self, entities: &[Entry]) -> Result<(), DeviceListingError> {
        use super::{Device, Media, Printer, Scale, Station};
        let mut station = None;
        let mut devices_station = None;
        let mut ids = std::collections::HashSet::new();
        for entity in entities {
            let id = entity.entity_id().ok_or(DeviceListingError::MissingId)?;
            if !ids.insert(id) {
                return Err(DeviceListingError::RepeatedId(id));
            }
            if entity.has::<Station>()? {
                if entity.has::<Device>()? || entity.has::<Printer>()? || entity.has::<Scale>()? || entity.has::<Media>()? {
                    return Err(DeviceListingError::MixedStation(id));
                }
                entity.get::<Station>()?;
                if station.replace(id).is_some() {
                    return Err(DeviceListingError::MultipleStations);
                }
            } else {
                let device = entity.get::<Device>()?;
                let printer = entity.get_opt::<Printer>()?;
                let scale = entity.get_opt::<Scale>()?;
                let media = entity.get_opt::<Media>()?;
                if printer.is_some() == scale.is_some() {
                    return Err(DeviceListingError::DeviceKind(id));
                }
                if media.is_some() && printer.is_none() {
                    return Err(DeviceListingError::ScaleMedia(id));
                }
                if media.is_some_and(|media| media.width.meters() <= 0.0 || media.height.is_some_and(|height| height.meters() <= 0.0)) {
                    return Err(DeviceListingError::InvalidMedia(id));
                }
                let owner = device.station.id().map_err(|_| DeviceListingError::DifferentStations)?;
                if devices_station.replace(owner).is_some_and(|previous| previous != owner) {
                    return Err(DeviceListingError::DifferentStations);
                }
            }
        }
        if station.zip(devices_station).is_some_and(|(listed, named)| listed != named) {
            return Err(DeviceListingError::DifferentStations);
        }
        Ok(())
    }

    /// Pairing requires a station even if it has no devices.
    pub fn validate_claim(&self, entities: &[Entry]) -> Result<(), DeviceListingError> {
        self.validate(entities)?;
        if !entities.iter().any(|entity| matches!(entity.has::<super::Station>(), Ok(true))) {
            return Err(DeviceListingError::MissingStation);
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DeviceListingError {
    #[error(transparent)]
    Read(#[from] ReadError),
    #[error("a device listing entity has no ID")]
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
