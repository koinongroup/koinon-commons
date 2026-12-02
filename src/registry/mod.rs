//! A registry's scopes, which stations serve them, and how a
//! station signs a person in there, registers for an application, learns which registrations the
//! registry keeps for it. Grants are withdrawn through ordinary authorized Ankurah events.
//! A registry is a server that joins applications and the
//! stations that share their devices with them, and keeps the lists of both.

mod for_grant;
mod id_token_sign_in;
mod kept_registrations;
mod registration;
mod scopes;
mod signed_in_person;

pub mod operations;

pub use for_grant::*;
pub use id_token_sign_in::*;
pub use kept_registrations::*;
pub use registration::*;
pub use scopes::*;
pub use signed_in_person::*;
