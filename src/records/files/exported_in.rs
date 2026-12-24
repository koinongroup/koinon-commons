use ankurah::{property::Ref, Component};
use serde::{Deserialize, Serialize};

use super::ExportRun;

/// The export run that last wrote this record to a file, so that the same record is
/// not sent to the books twice unnoticed. It goes on naming a run that was undone, which is
/// closed.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "exported_in.evpack")]
#[component(no_ffi)]
pub struct ExportedIn {
    #[active_type(LWW)]
    pub exported_in: Ref<ExportRun>,
}
