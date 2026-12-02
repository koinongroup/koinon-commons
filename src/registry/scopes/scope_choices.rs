use ankurah::Component;
use ankurah_commons::envelope::{EntityRows, EnvelopeComponent};

/// The scopes offered to a signed-in person during registration. A scope row carries
/// the shared `Scope` and, when the person may register there, `Registrable`.
/// Scope nesting is expressed by ordinary `subscope_of` edges, without a depth limit.
/// A person with no available scope may request a `FirstScope` instead.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "scope_choices.evpack")]
#[component(no_ffi)]
pub struct ScopeChoices {
    /// A row for each scope and sub-scope, each sub-scope after its scope.
    #[active_type(LWW)]
    pub scopes: EntityRows,
}
