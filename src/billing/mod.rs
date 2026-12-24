//! What work is charged at, and to whom: whether a record is billable, what an hour costs, the
//! client who pays and by when, and what the books call either side.

mod accounting_name;
mod billable;
mod client;
mod for_client;
mod hourly_rate;
mod payment_terms;

pub use accounting_name::*;
pub use billable::*;
pub use client::*;
pub use for_client::*;
pub use hourly_rate::*;
pub use payment_terms::*;
