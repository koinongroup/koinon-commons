use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;
use serde::{Deserialize, Serialize};

/// That the device on this entity weighs. A reading is not recorded: it carries its own
/// unit, and is out of date as soon as it is read.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "scale.evpack")]
#[component(no_ffi)]
pub struct Scale {}
