use ankurah::Component;
use serde::{Deserialize, Serialize};

/// A body of work that tasks and time belong to: a part of its space, which may hold many
/// projects. This component has no property of its own and marks a scope as a project: the
/// Ankurah Commons' `Scope`, `Title` and `Ownership` are on the same entity, and the Ankurah
/// Commons' `subscope_of` edge says which `Space` it is a part of. Its owner is the owner of that
/// space. The project's `BillingDetails` are a record of their own, which is `About` the project and
/// made with it.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "project.evpack")]
#[component(no_ffi)]
pub struct Project {}
