use ankurah::Component;
use ankurah::EntityId;
use ankurah_commons::envelope::{DecodeError, DecodedRows, EntityRows, EnvelopeComponent, Limits, ReadError};

/// What a registry knows of printers and their stock: the answer to a `DoListCatalog`. A row for
/// each stock the registry offers, under its record's entity id, holds `Media`; then a row for each
/// `PrinterFingerprint`, under its record's entity id, in the registry's order, by which the first
/// that names a driver decides.
// OPEN: a stock in the catalog is the devices' `Media`, which a person's pick is copied into
// whole, rather than a model of the catalog's own with the same name, width and height. Lean:
// yes, since both mean a stock, and no record of a catalog's own model of stock exists yet.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "catalog.evpack")]
#[component(no_ffi)]
pub struct Catalog {
    /// A row for each stock, then a row for each printer fingerprint, in that order.
    #[active_type(LWW)]
    pub entries: EntityRows,
}

impl Catalog {
    /// Reads stocks followed by printer fingerprints, preserving the order that decides which
    /// fingerprint matches a driver. Every row names a different record and has one kind.
    pub fn read(&self, limits: &Limits) -> Result<DecodedRows, CatalogError> {
        use super::PrinterFingerprint;
        use crate::devices::Media;
        let rows = self.entries.decode(limits)?;
        let mut ids = std::collections::HashSet::new();
        let mut fingerprints = false;
        for row in rows.iter() {
            let id = row.entity_id().ok_or(CatalogError::MissingId)?;
            if !ids.insert(id) {
                return Err(CatalogError::RepeatedId(id));
            }
            let (media, fingerprint) = row.get::<(Option<Media>, Option<PrinterFingerprint>)>()?;
            match (media, fingerprint) {
                (Some(_), None) if fingerprints => return Err(CatalogError::StockAfterFingerprint(id)),
                (Some(media), None) => {
                    if media.width.meters() <= 0.0 || media.height.is_some_and(|height| height.meters() <= 0.0) {
                        return Err(CatalogError::InvalidMedia(id));
                    }
                }
                (None, Some(_)) => fingerprints = true,
                _ => return Err(CatalogError::RowKind(id)),
            }
        }
        Ok(rows)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error(transparent)]
    Decode(#[from] DecodeError),
    #[error(transparent)]
    Read(#[from] ReadError),
    #[error("a catalog row has no entity id")]
    MissingId,
    #[error("the catalog repeats record {0}")]
    RepeatedId(EntityId),
    #[error("catalog record {0} must be stock or a printer fingerprint, and cannot be both")]
    RowKind(EntityId),
    #[error("stock {0} follows a printer fingerprint")]
    StockAfterFingerprint(EntityId),
    #[error("stock {0} must have positive width and, for fixed stock, positive height")]
    InvalidMedia(EntityId),
}
