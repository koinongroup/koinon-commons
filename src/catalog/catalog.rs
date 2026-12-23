use crate::requests::Entry;
use ankurah::{stream::Error as ReadError, Component, EntityId};

/// Marks an ordered catalog. Stock precedes printer fingerprints. The
/// first matching fingerprint determines which formats a driver supports.
/// Static catalog entries can be anonymous. Stored entries retain their IDs.
#[derive(Component, Debug, Clone, PartialEq)]
#[component(mint = "catalog.evpack", no_ffi)]
pub struct Catalog {}

impl Catalog {
    /// Validate catalog entities in stream order, excluding the entry point.
    pub fn validate(&self, entities: &[Entry]) -> Result<(), CatalogError> {
        use super::PrinterFingerprint;
        use crate::devices::Media;
        let mut fingerprints = false;
        let mut ids = std::collections::HashSet::new();
        for (index, entry) in entities.iter().enumerate() {
            if let Some(id) = entry.entity_id() {
                if !ids.insert(id) {
                    return Err(CatalogError::RepeatedId(id));
                }
            }
            let position = index + 1;
            match (entry.get_opt::<Media>()?, entry.get_opt::<PrinterFingerprint>()?) {
                (Some(_), None) if fingerprints => return Err(CatalogError::StockAfterFingerprint(position)),
                (Some(media), None) => {
                    if media.width.meters() <= 0.0 || media.height.is_some_and(|height| height.meters() <= 0.0) {
                        return Err(CatalogError::InvalidMedia(position));
                    }
                }
                (None, Some(_)) => fingerprints = true,
                _ => return Err(CatalogError::RowKind(position)),
            }
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error(transparent)]
    Read(#[from] ReadError),
    #[error("the catalog repeats record {0}")]
    RepeatedId(EntityId),
    #[error("catalog entry {0} must be either stock or a printer fingerprint")]
    RowKind(usize),
    #[error("stock at position {0} follows a printer fingerprint")]
    StockAfterFingerprint(usize),
    #[error("stock at position {0} must have positive width and, for fixed stock, positive height")]
    InvalidMedia(usize),
}
