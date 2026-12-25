use ankurah::Component;
use serde::{Deserialize, Serialize};

/// What a space knows of billing the client or the project that `About` names, beside what that is
/// called. It is a record of its own because whoever may read a record reads all of it, and more
/// people may know a client's name than its terms. This component has no property of its own. Each
/// client and each project has one such record, made with it.
///
/// On the same entity, each when it applies and each said of the record that `About` names:
/// `AccountingName`; and of a client `EmailAddress`, `PaymentTerms` and the Ankurah Commons'
/// `Note`. Said of the details themselves are the Ankurah Commons' `ScopeMember`, which names the
/// space, and its `Ownership`, which names the owner of that space.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "billing_details.evpack")]
#[component(no_ffi)]
pub struct BillingDetails {}
