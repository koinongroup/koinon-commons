use ankurah::Component;
use serde::{Deserialize, Serialize};

/// How many days after its date an invoice to this party, or to the one that this record is
/// `About`, falls due; 0 is due on receipt. None while no terms of its own hold. The billing details
/// of a client carry it when the client has terms of its own. A tool's own record of how a space
/// bills can carry it too, as what holds for every other client.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "payment_terms.evpack")]
#[component(no_ffi)]
pub struct PaymentTerms {
    #[active_type(LWW)]
    pub payment_terms: Option<i64>,
}
