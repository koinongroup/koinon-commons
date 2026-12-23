use crate::requests::Entry;
use ankurah::Component;

/// Registers a device host for an application in one scope. Beside `Request`, it
/// carries `StationAssignment`, `ForApplication`, and either `ScopeMember` naming
/// an existing scope or `FirstScope` asking the registration server to create one.
/// The server validates the signed-in person's authority before creating a grant.
///
/// The response names the application and its `Registration`. Withdrawing authority
/// later closes the grant through an ordinary authorized Ankurah event.
#[derive(Component, Debug, Clone, PartialEq)]
#[component(mint = "do_register.evpack")]
#[component(no_ffi)]
#[component(must_understand)]
pub struct DoRegister {}

impl DoRegister {
    /// A registration names one existing scope or requests one first scope.
    pub fn check_scope(request: &Entry) -> Result<(), RegistrationScopeError> {
        use crate::registry::{FirstScope, ScopeMember};
        match (
            request.has::<ScopeMember>().map_err(|_| RegistrationScopeError::Missing)?,
            request.has::<FirstScope>().map_err(|_| RegistrationScopeError::Missing)?,
        ) {
            (true, false) | (false, true) => Ok(()),
            (false, false) => Err(RegistrationScopeError::Missing),
            (true, true) => Err(RegistrationScopeError::Conflicting),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RegistrationScopeError {
    #[error("a registration requires an existing scope or a first scope")]
    Missing,
    #[error("a registration cannot name both an existing scope and a first scope")]
    Conflicting,
}
