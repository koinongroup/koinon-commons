use ankurah::Component;
use serde::{Deserialize, Serialize};

/// What the space's accounting system calls this record, or the one that it is `About`, spelled as
/// that system spells it: a customer's name for a client, a product or service for a project. None
/// while it has no name of its own there.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "accounting_name.evpack")]
#[component(no_ffi)]
pub struct AccountingName {
    #[active_type(LWW)]
    pub accounting_name: Option<String>,
}
