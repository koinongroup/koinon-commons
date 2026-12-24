use ankurah::Component;
use serde::{Deserialize, Serialize};

/// A record kept so that others can be made like it. This component has no property
/// of its own. A saved time entry is a `TimeEntry` that is also a `Template`: it has
/// what a new entry starts with, and no `Span`.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "template.evpack")]
#[component(no_ffi)]
pub struct Template {}
