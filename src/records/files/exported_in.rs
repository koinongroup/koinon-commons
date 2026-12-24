use ankurah::{property::Ref, Component};
use serde::{Deserialize, Serialize};

use super::ExportRun;

/// The export run that this record was billed on, so that the same record is not sent to the
/// books twice unnoticed. A run that wrote the record to a file without billing it is not
/// named here.
///
/// The record is billed until the run is undone, which the Ankurah Commons' `Closed` on the run
/// says. While it is billed and the run carries `File`, it is locked: what was billed is not
/// edited in place, but corrected by a record that `Replaces` this one. A record that `Replaces`
/// another carries the same value as the one it replaces.
///
/// The value is never emptied. It goes on naming a run that was undone, until the record is
/// billed on another.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "exported_in.evpack")]
#[component(no_ffi)]
pub struct ExportedIn {
    #[active_type(LWW)]
    pub exported_in: Ref<ExportRun>,
}
