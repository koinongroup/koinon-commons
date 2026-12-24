use ankurah::Component;
use serde::{Deserialize, Serialize};

/// The colour a person gave the record to tell it from its neighbours, as a
/// hexadecimal value such as `#2f6f4f`. None while nobody has chosen one.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "color.evpack")]
#[component(no_ffi)]
pub struct Color {
    #[active_type(LWW)]
    pub color: Option<String>,
}
