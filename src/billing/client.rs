use ankurah::Component;
use serde::{Deserialize, Serialize};

/// A customer, and not a program: a party that the space named by the Ankurah Commons'
/// `ScopeMember` bills. This component has no property of its own: the Ankurah Commons'
/// `Title` is what the space calls the client, and its `Ownership` names the owner of the space,
/// whose record this is. The client's `BillingDetails` are a record of their own, which is `About`
/// the client and made with it.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "client.evpack")]
#[component(no_ffi)]
pub struct Client {}
