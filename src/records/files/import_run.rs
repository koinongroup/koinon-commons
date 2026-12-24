use ankurah::Component;
use serde::{Deserialize, Serialize};

/// One run that brought records in from a file. This component has no property of
/// its own. The file is `File` and what it was recognised as is `FileFormat`, on the same
/// entity. A record the run made names it in the Ankurah Commons' `Via`, under
/// `generated_by`. The Ankurah Commons' `Closed` on a run says that it was undone, not that
/// it has finished.
///
/// A run always carries `ImportProgress`, which says how far it has come. Do not count on the
/// records of one without it.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "import_run.evpack")]
#[component(no_ffi)]
pub struct ImportRun {}
