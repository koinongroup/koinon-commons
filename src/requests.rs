//! Select one operation before reading the request's components or checking authority.

use ankurah::EntityId;
use ankurah_commons::{
    envelope::{Envelope, EnvelopeComponent, ReadError},
    requests::Request,
};

use crate::{
    authority::InvitationClaim,
    catalog::operations::DoListCatalog,
    devices::operations::DoListDevices,
    jobs::operations::{DoPrint, DoWeigh},
    registry::{
        operations::{DoListRegistrations, DoRegister},
        IdTokenSignIn,
    },
};

/// Returns the selected operation's full minted entity ID, counting known operations even
/// when their sender did not mark them must-understand. If no known operation is present,
/// unknown mandatory components are reported by ID so the receiver can explain its refusal.
/// The receiver must then read the selected operation's tuple strictly and validate its grant;
/// selecting an operation alone does not accept other components or authorize the request.
pub fn request_operation(request: &Envelope) -> Result<EntityId, RequestShapeError> {
    let operations = [
        (request.has::<DoPrint>(), DoPrint::id()),
        (request.has::<DoWeigh>(), DoWeigh::id()),
        (request.has::<DoListDevices>(), DoListDevices::id()),
        (request.has::<InvitationClaim>(), InvitationClaim::id()),
        (request.has::<IdTokenSignIn>(), IdTokenSignIn::id()),
        (request.has::<DoRegister>(), DoRegister::id()),
        (request.has::<DoListRegistrations>(), DoListRegistrations::id()),
        (request.has::<DoListCatalog>(), DoListCatalog::id()),
    ];
    let mut present = operations.into_iter().filter_map(|(present, id)| present.then_some(id));
    let Some(operation) = present.next() else {
        let (_, components) = request.get_and_not_understood::<Option<Request>>()?;
        return Err(if components.is_empty() { RequestShapeError::NoOperation } else { RequestShapeError::NotUnderstood { components } });
    };
    if present.next().is_some() {
        return Err(RequestShapeError::MultipleOperations);
    }
    Ok(operation)
}

#[derive(Debug, thiserror::Error)]
pub enum RequestShapeError {
    #[error(transparent)]
    Read(#[from] ReadError),
    #[error("the request contains unknown mandatory components: {components:?}")]
    NotUnderstood { components: Vec<EntityId> },
    #[error("the request names no known operation")]
    NoOperation,
    #[error("the request names more than one known operation")]
    MultipleOperations,
}
