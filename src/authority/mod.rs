//! Application associations, discovery information and direct pairing invitations.
//!
//! Applications are the Ankurah Commons' `Principal` records with kind `Application`.
//! `KeyOwnership` identifies the key controlling a record, and `authority::Grant` records
//! delegated permissions and targets. Closing a grant is an ordinary Ankurah event.
//! The receiver validates authority against its local records before performing a job.

mod applications;
pub use applications::*;
