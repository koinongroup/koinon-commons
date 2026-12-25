use ankurah::Component;
use serde::{Deserialize, Serialize};

/// The time zone a record's times are read in, as an IANA name such as
/// `America/Los_Angeles`, so that a span falls on the right local day.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "time_zone.evpack")]
#[component(no_ffi)]
pub struct TimeZone {
    #[active_type(LWW)]
    pub time_zone: String,
}
