use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;
use ankurah_commons::property::measure::Distance;
use serde::{Deserialize, Serialize};

/// A stock, by its name and size in metres. On a printer's entity it is the stock loaded in the printer,
/// as a person last said, not as the printer senses it: after a change of stock it is right
/// again once someone says what the new stock is. On an entry of a registry's catalog it is a
/// stock the registry offers, from which a person picks what a printer is loaded with. The pick
/// is written whole on the printer's entity, name and size, and not as a reference to the
/// catalog, so that it reads the same on every server the station is signed in to.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "media.evpack")]
#[component(no_ffi)]
pub struct Media {
    /// What people call the stock, such as "4x6".
    #[active_type(LWW)]
    pub name: String,
    /// Greater than zero, in metres.
    pub width: Distance,
    /// Greater than zero, in metres. None for continuous stock, which has no fixed length.
    #[active_type(LWW)]
    pub height: Option<Distance>,
}
