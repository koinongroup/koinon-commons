//! Select one operation before reading the request's components or checking authority.

use ankurah::{
    stream::{Error as ReadError, ReadAccess, ReadEntity, StreamEntity},
    BaseComponent, EntityId,
};
use ankurah_commons::requests::Request;

/// A resident entity in a fully received message.
pub type Entry = StreamEntity<ReadAccess<'static>>;

/// The wire identity of a minted operation, also used in grants.
pub fn component_id<C: BaseComponent>() -> EntityId {
    C::descriptor().explicit_id.expect("Pylon operations have a mint")
}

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
pub fn request_operation(request: &Entry) -> Result<EntityId, RequestShapeError> {
    let operations = [
        (request.has::<DoPrint>()?, component_id::<DoPrint>()),
        (request.has::<DoWeigh>()?, component_id::<DoWeigh>()),
        (request.has::<DoListDevices>()?, component_id::<DoListDevices>()),
        (request.has::<InvitationClaim>()?, component_id::<InvitationClaim>()),
        (request.has::<IdTokenSignIn>()?, component_id::<IdTokenSignIn>()),
        (request.has::<DoRegister>()?, component_id::<DoRegister>()),
        (request.has::<DoListRegistrations>()?, component_id::<DoListRegistrations>()),
        (request.has::<DoListCatalog>()?, component_id::<DoListCatalog>()),
    ];
    let mut present = operations.into_iter().filter_map(|(present, id)| present.then_some(id));
    let Some(operation) = present.next() else {
        return Err(match request.with_entity(|entry| entry.require_understood::<(Request,)>()) {
            Err(ReadError::NotUnderstood(components)) => RequestShapeError::NotUnderstood { components },
            Err(error) => error.into(),
            Ok(()) => RequestShapeError::NoOperation,
        });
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
