//! How records name applications, and how a computer claims a pairing invitation.

mod for_application;
mod host_name;
mod hosting;
mod invitation_claim;
mod invitation_secret;

pub use for_application::*;
pub use host_name::*;
pub use hosting::*;
pub use invitation_claim::*;
pub use invitation_secret::*;
