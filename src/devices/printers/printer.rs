use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;
use serde::{Deserialize, Serialize};

use crate::mime_type::MimeTypes;

/// That the device on this entity prints, as the computer's print system describes it.
/// What it is loaded with is `Media`, on the same entity.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "printer.evpack")]
#[component(no_ffi)]
pub struct Printer {
    /// The name of the driver that the print system uses for it, such as "Zebra ZPL Label
    /// Printer": on macOS what the queue reports as its make and model, on Windows the name
    /// of its driver. Every queue has one, though it may name a generic driver and say
    /// nothing of the physical printer. It does not establish the printer's language or printhead;
    /// the device host needs local device information for those facts.
    #[active_type(LWW)]
    pub driver: String,
    /// The formats of document the print system accepts for it, as MIME types, in the order
    /// the print system lists them, such as `application/pdf`, or `application/vnd.cups-raw`
    /// for bytes passed to the printer untouched. A caller chooses what to send by them, and a
    /// station refuses a document in a format they do not list.
    #[active_type(LWW)]
    pub document_formats: MimeTypes,
}
