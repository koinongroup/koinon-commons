use ankurah::Component;
use serde::{Deserialize, Serialize};

/// The bytes of the file that `File` names, on the same entity. They have a record of their own,
/// apart from the export run that wrote the file, which is `About`, so that a query for runs does
/// not bring every file with it. That record names the run's space and owner, in the Ankurah
/// Commons' `ScopeMember` and `Ownership`. It is made with the run and never changed.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "file_content.evpack")]
#[component(no_ffi)]
pub struct FileContent {
    #[active_type(LWW)]
    pub file_content: Vec<u8>,
}
