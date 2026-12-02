use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

use super::{WeightStatus, WeightUnit, WeightValue};

/// What a scale read, in the unit it read in, and whether it had settled: the answer to a weigh,
/// which a registry passes on to the caller that asked. It is out of date as soon as it is read,
/// so a station keeps none; a log of weighs could.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "scale_reading.evpack")]
#[component(no_ffi)]
pub struct ScaleReading {
    /// Whether the value can be taken as the weight on the scale.
    #[active_type(LWW)]
    pub status: WeightStatus,
    /// The weight in `unit`, as the scale gave it.
    pub value: WeightValue,
    #[active_type(LWW)]
    pub unit: WeightUnit,
}
