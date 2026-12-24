use ankurah::Component;
use serde::{Deserialize, Serialize};

/// One run that wrote records out to a file. This component has no property of its
/// own. What kind of file it wrote is `FileFormat`, the period it covered is `Span`, and the
/// file, where it was kept, is `File`, on the same entity. The Ankurah Commons' `Closed` on a
/// run says that it was undone, not that it has finished.
///
/// A run with neither `FileFormat` nor `File` stands for what another tool had written out
/// before the records were brought here. The import that brought them is the Ankurah Commons'
/// `Via`, under `generated_by`.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "export_run.evpack")]
#[component(no_ffi)]
pub struct ExportRun {}
