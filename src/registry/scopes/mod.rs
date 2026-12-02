//! Scope choices and the device host a registration serves.
//! Scope definitions, membership and nesting use the Ankurah Commons.

mod first_scope;
mod registrable;
mod scope_choices;
mod station_assignment;

pub use ankurah_commons::scopes::{Scope, ScopeMember};
pub use first_scope::*;
pub use registrable::*;
pub use scope_choices::*;
pub use station_assignment::*;
