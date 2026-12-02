use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;
use serde::{Deserialize, Serialize};

use crate::public_key::PublicKey;

/// A node that offers the printers and scales on its computer to the servers it is signed in
/// to, such as an installed copy of Pylon: what a server lists as a station, and what each of
/// its devices names.
///
/// The station makes this record once and is the only one to change it. Its retirement is
/// the Ankurah Commons' `Closed`, on the same entity.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "station.evpack")]
#[component(no_ffi)]
pub struct Station {
    /// The key of the station's iroh endpoint, which each of its connections proves, so that a
    /// server recognises the station by it. It never changes: a node set up anew, under a new
    /// key, is another station.
    #[active_type(LWW)]
    pub public_key: PublicKey,
    /// What a person called it, such as "Pack bench 3".
    #[active_type(LWW)]
    pub name: String,
}
