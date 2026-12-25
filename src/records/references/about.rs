use ankurah::Component;
use ankurah_commons::property::DynRef;
use serde::{Deserialize, Serialize};

/// The one record that this one is about, in any application: the task, the order or the job
/// that time was spent on, or the record that this one says more of, as `FileContent` does of an
/// export run and `BillingDetails` of a client or a project. None once it is about nothing.
///
/// A record that may be about several says so with the Ankurah Commons' `concerns` edges, one
/// for each. So a reader who wants everything about a record asks for both.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "about.evpack")]
#[component(no_ffi)]
pub struct About {
    pub about: Option<DynRef>,
}
