use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

/// Asks a registry what it knows of printers and their stock, so that a person can pick what a
/// printer is loaded with and a station can tell which formats a printer takes. Beside `Request`,
/// it requires nothing. It is answered with `Response` and the registry's `Catalog`.
///
/// A receiver must understand it, so that one that does not know it refuses the request, naming
/// it.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "do_list_catalog.evpack")]
#[component(no_ffi)]
#[envelope(must_understand)]
pub struct DoListCatalog {}
