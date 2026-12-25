use ankurah::Component;
use serde::{Deserialize, Serialize};

/// One run that wrote records out to a file. This component has no property of its
/// own. What kind of file it wrote is `FileFormat`, which file is `File`, and the period it
/// covered is `Span`, on the same entity. A run with a `Span` carries the `TimeZone` too by whose
/// clocks its days were cut, since without it the first and the last of them can only be guessed.
/// The bytes of the file are `FileContent`, on a record that is `About` the run. The Ankurah
/// Commons' `ScopeMember` names the space whose records it wrote, and its `Ownership` the owner of
/// that space, whose record the run is. The Ankurah Commons' `Closed` on a run says that it was
/// undone, not that it has finished.
///
/// A run that wrote a file always carries both `FileFormat` and `File`. A run with neither
/// stands for records that were billed before they were brought here. The import that brought
/// them is the Ankurah Commons' `Via`, under `generated_by`. The `Span` of such a run goes from the
/// first to the last of the days on which the records it was made for began, each day by the
/// record's own `TimeZone`; the two ends are midnights by the run's. Not every record of those
/// days was billed. Which were, and which was the last, `ExportedIn` says on each.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "export_run.evpack")]
#[component(no_ffi)]
pub struct ExportRun {}
