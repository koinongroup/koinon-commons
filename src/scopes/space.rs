use ankurah::Component;
use serde::{Deserialize, Serialize};

/// A scope that one principal owns together with all that is recorded in it, such as projects, the
/// time spent on them and the clients who pay for it. This component has no property of its own and
/// marks a scope as a space: the Ankurah Commons' `Scope`, `Title` and `Ownership` are on the same
/// entity, and `Ownership` says whose space it is.
///
/// A space is part of no other scope, and a scope is a space from its creation or never. A project,
/// a client or a time entry in a space names the same owner, in an `Ownership` of its own. So
/// whoever looks for spaces asks for `Space`, and not for a scope with an owner.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "space.evpack")]
#[component(no_ffi)]
pub struct Space {}
