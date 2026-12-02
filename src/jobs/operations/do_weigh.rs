use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

/// Reads the scale named by `ForDevice` after validating the requesting
/// application's grant. It names no job, so repeating the request reads again.
/// The response carries `ScaleReading`; no document attachment follows.
/// A receiver must understand this operation.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "do_weigh.evpack")]
#[component(no_ffi)]
#[envelope(must_understand)]
pub struct DoWeigh {}
