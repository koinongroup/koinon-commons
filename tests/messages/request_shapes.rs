//! Clearing a must-understand flag does not hide a conflicting known operation.

use super::*;
use ankurah_commons::requests::Request;
use koinon_commons::registry::{
    operations::{DoRegister, RegistrationScopeError},
    FirstScope, ScopeMember,
};

// Same mint, but a sender that did not mark the operation mandatory.
#[derive(ankurah::Component)]
#[component(mint = "../../src/jobs/operations/do_print.evpack", no_ffi)]
struct OptionalPrint {}
#[derive(ankurah::Component)]
#[component(mint = "../../src/jobs/operations/do_weigh.evpack", no_ffi)]
struct OptionalWeigh {}

#[test]
fn operation_selection_refuses_conflicts_even_when_unflagged() {
    for request in [
        message((DoPrint {}, DoWeigh {})),
        message((DoPrint {}, OptionalWeigh {})),
        message((OptionalPrint {}, DoWeigh {})),
        message((OptionalPrint {}, OptionalWeigh {})),
    ] {
        assert!(matches!(request_operation(&request), Err(RequestShapeError::MultipleOperations)));
    }
    assert!(matches!(request_operation(&message(Request { request_id: Ulid::new() })), Err(RequestShapeError::NoOperation)));
    assert_eq!(request_operation(&message(OptionalWeigh {})).unwrap(), component_id::<DoWeigh>());
}

#[test]
fn registration_requires_one_existing_scope_or_one_first_scope() {
    let existing = || ScopeMember { scope: Ref::new(entity(40)) };
    let first = || FirstScope { name: Name::new("Warehouse").unwrap() };
    assert_eq!(DoRegister::check_scope(&message((DoRegister {}, existing()))), Ok(()));
    assert_eq!(DoRegister::check_scope(&message((DoRegister {}, first()))), Ok(()));
    assert_eq!(DoRegister::check_scope(&message(DoRegister {})), Err(RegistrationScopeError::Missing));
    assert_eq!(DoRegister::check_scope(&message((DoRegister {}, existing(), first()))), Err(RegistrationScopeError::Conflicting));
}
