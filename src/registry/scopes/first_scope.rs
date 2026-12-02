use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

use crate::name::Name;

/// A first scope that the registration server creates for a signed-in person.
/// A registration names this or a shared `ScopeMember`, never both.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "first_scope.evpack")]
#[component(no_ffi)]
pub struct FirstScope {
    /// What the person calls the scope, such as "Acme", under which the registry lists it.
    #[active_type(LWW)]
    pub name: Name,
}
