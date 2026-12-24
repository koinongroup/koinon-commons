use ankurah::Component;
use ankurah_commons::property::Timestamp;
use serde::{Deserialize, Serialize};

/// The stretch of time a record covers, from `started` up to but not including
/// `ended`: the time worked, the days an export covered, the period a rate holds for.
///
/// The Ankurah Commons' `PhysicalActivity` and `ActivityInterval` hold their times in
/// properties of their own, so this component is put on neither.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "span.evpack")]
#[component(no_ffi)]
pub struct Span {
    /// The start, inclusive.
    pub started: Timestamp,
    /// The end, exclusive. None while it is still going on.
    #[active_type(LWW)]
    pub ended: Option<Timestamp>,
}
