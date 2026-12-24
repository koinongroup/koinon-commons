use ankurah::Component;
use serde::{Deserialize, Serialize};

/// An address at which the principal or party on this entity receives email. None while there is
/// none.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "email_address.evpack")]
#[component(no_ffi)]
pub struct EmailAddress {
    #[active_type(LWW)]
    pub email_address: Option<String>,
}
