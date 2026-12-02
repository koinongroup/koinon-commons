//! Clearing a must-understand flag does not hide a conflicting known operation.

use super::*;
use ankurah_commons::{
    envelope::{ComponentTuple, EncodeError, PropertyReader, PropertyWriter},
    requests::Request,
};
use koinon_commons::registry::{
    operations::{DoRegister, RegistrationScopeError},
    FirstScope, ScopeMember,
};

struct Unflagged<C>(C);
impl<C: EnvelopeComponent> EnvelopeComponent for Unflagged<C> {
    fn id() -> EntityId {
        C::id()
    }
    const MUST_UNDERSTAND: bool = false;
    fn write_properties(&self, writer: &mut PropertyWriter) -> Result<(), EncodeError> {
        self.0.write_properties(writer)
    }
    fn read_properties(reader: &PropertyReader<'_>) -> Result<Self, ReadError> {
        C::read_properties(reader).map(Self)
    }
}
fn envelope<C: ComponentTuple>(components: C) -> Envelope {
    Envelope::new(components).unwrap()
}

#[test]
fn operation_selection_refuses_conflicts_even_when_unflagged() {
    for request in [
        envelope((DoPrint {}, DoWeigh {})),
        envelope((DoPrint {}, Unflagged(DoWeigh {}))),
        envelope((Unflagged(DoPrint {}), DoWeigh {})),
        envelope((Unflagged(DoPrint {}), Unflagged(DoWeigh {}))),
    ] {
        assert!(matches!(request_operation(&request), Err(RequestShapeError::MultipleOperations)));
    }
    assert!(matches!(request_operation(&envelope(Request { request_id: Ulid::new() })), Err(RequestShapeError::NoOperation)));
    assert_eq!(request_operation(&envelope(Unflagged(DoWeigh {}))).unwrap(), DoWeigh::id());
}

#[test]
fn registration_requires_one_existing_scope_or_one_first_scope() {
    let existing = || ScopeMember { scope: Ref::new(entity(40)) };
    let first = || FirstScope { name: Name::new("Warehouse").unwrap() };
    assert_eq!(DoRegister::check_scope(&envelope((DoRegister {}, existing()))), Ok(()));
    assert_eq!(DoRegister::check_scope(&envelope((DoRegister {}, first()))), Ok(()));
    assert_eq!(DoRegister::check_scope(&envelope(DoRegister {})), Err(RegistrationScopeError::Missing));
    assert_eq!(
        DoRegister::check_scope(&envelope((DoRegister {}, Unflagged(existing()), first()))),
        Err(RegistrationScopeError::Conflicting)
    );
}
