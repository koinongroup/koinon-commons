use ankurah::Component;
use ankurah_commons::property::DynRef;
use serde::{Deserialize, Serialize};

/// The one record that this one is about, in any application: the task, the order or the job
/// that time was spent on, or the export run whose file a `FileContent` holds. None once it is
/// about nothing.
///
/// A record that may be about several says so with the Ankurah Commons' `concerns` edges, one
/// for each. So a reader who wants everything about a record asks for both.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "about.evpack")]
#[component(no_ffi)]
pub struct About {
    pub about: Option<DynRef>,
}
