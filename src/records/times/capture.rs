use ankurah::Component;
use serde::{Deserialize, Serialize};

/// How a record's times came to be known, as one word in snake case: `timer`, when
/// the application saw the work start and stop; `typed`, when a person gave both
/// times; `total`, when a person gave only a length and the application placed it;
/// `imported`, when they came in from a file; `rebuilt`, when they were worked out
/// afterwards from other evidence.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "capture.evpack")]
#[component(no_ffi)]
pub struct Capture {
    #[active_type(LWW)]
    pub capture: String,
}
