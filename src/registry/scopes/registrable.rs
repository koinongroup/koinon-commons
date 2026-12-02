use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

/// Marks a scope offered during sign-in as one where the person may register a station.
/// The server still validates that person's authority when registration is requested.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "registrable.evpack")]
#[component(no_ffi)]
pub struct Registrable {}
