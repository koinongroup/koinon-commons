//! Shared response components and the refusal codes used by Pylon's protocol.

pub use ankurah_commons::requests::{NotUnderstood, Refusal};

pub const NOT_SIGNED_IN: &str = "not_signed_in";
pub const CREDENTIAL_REFUSED: &str = "credential_refused";
pub const NOT_AUTHORIZED: &str = "not_authorized";
pub const NOT_FOUND: &str = "not_found";
pub const DEVICE_UNAVAILABLE: &str = "device_unavailable";
pub const BAD_REQUEST: &str = "bad_request";
pub const UNSUPPORTED: &str = "unsupported";
pub const INTERNAL_FAILURE: &str = "internal_failure";
pub const NOT_UNDERSTOOD: &str = "not_understood";
