use ankurah::Component;

/// Marks the scopes offered at sign-in. Each identified scope carries
/// `Scope` and `Title`, with `Registrable` when the whole scope is available.
/// A `subscope_of` edge points from a child to a parent.
/// The same scope can have several parents, in any stream order.
#[derive(Component, Debug, Clone, PartialEq)]
#[component(mint = "scope_choices.evpack")]
#[component(no_ffi)]
pub struct ScopeChoices {}
