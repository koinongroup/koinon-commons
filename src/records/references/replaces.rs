use ankurah::Component;
use ankurah_commons::property::DynRef;
use serde::{Deserialize, Serialize};

/// The record this one takes the place of: a corrected time entry names the entry it
/// corrects, and both parts of an entry that was split name that entry. So whoever goes from a
/// record to what took its place asks for all that name it, and leaves out those that were put
/// forward for an answer and not accepted.
///
/// A record carries this component from the moment it is made, though a correction may still wait
/// for an answer. Once the correction is accepted, or at once where nobody has to accept it, the
/// application closes the record named here: the Ankurah Commons' `Closed`, with the outcome
/// `superseded`.
///
/// Why is the Ankurah Commons' `Reason`, and whether it was accepted is the Ankurah Commons'
/// `Acceptance`, both on the same entity.
///
/// The Ankurah Commons' `supersedes` edge also says that one record replaces another. So a
/// reader of a record's history asks for both.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "replaces.evpack")]
#[component(no_ffi)]
pub struct Replaces {
    pub replaces: DynRef,
}
