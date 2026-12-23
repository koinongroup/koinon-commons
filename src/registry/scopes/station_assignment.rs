use ankurah::{property::Ref, Component};
use serde::{Deserialize, Serialize};

use crate::devices::Station;

/// The device host a registration is for. The same entity carries `ScopeMember`
/// for the scope it serves; this component does not define scope membership.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "station_assignment.evpack")]
#[component(no_ffi)]
pub struct StationAssignment {
    pub station: Ref<Station>,
}
