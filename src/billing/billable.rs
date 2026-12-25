use ankurah::Component;
use serde::{Deserialize, Serialize};

/// Whether the time or work on this record is charged to someone. On a project it is
/// what a new time entry starts with.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "billable.evpack")]
#[component(no_ffi)]
pub struct Billable {
    #[active_type(LWW)]
    pub billable: bool,
}
