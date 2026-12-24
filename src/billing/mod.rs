//! What work is charged at, and to whom: whether a record is billable, what an hour costs, the
//! client who pays, and the billing details of a client or a project, such as what the books call
//! it and by when a client pays.

mod accounting_name;
mod billable;
mod billing_details;
mod client;
mod for_client;
mod hourly_rate;
mod payment_terms;

pub use accounting_name::*;
pub use billable::*;
pub use billing_details::*;
pub use client::*;
pub use for_client::*;
pub use hourly_rate::*;
pub use payment_terms::*;
