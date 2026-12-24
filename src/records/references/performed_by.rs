use ankurah::{property::Ref, Component};
use ankurah_commons::identity::Principal;
use serde::{Deserialize, Serialize};

/// Who did what the record describes, such as who worked the time of a time entry. Not who
/// recorded it, which is the Ankurah Commons' `Created`.
///
/// The Ankurah Commons' `PhysicalActivity` names who did it in a property of its own, so this
/// component is not put on one.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "performed_by.evpack")]
#[component(no_ffi)]
pub struct PerformedBy {
    pub performed_by: Ref<Principal>,
}
