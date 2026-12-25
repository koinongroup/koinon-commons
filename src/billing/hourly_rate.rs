use ankurah::Component;
use serde::{Deserialize, Serialize};

/// A price for an hour of work: `amount` in the smallest unit of `currency`, which is
/// a three-letter code such as `USD`. The period it holds for is `Span`, what it
/// prices is the space or project named by the Ankurah Commons' `ScopeMember`, narrowed to
/// one client by `ForClient`, and whose record it is, the owner of that space or project, is the
/// Ankurah Commons' `Ownership`, all on the same entity.
/// A rate is never edited: a new price is a new record, which takes effect when its `Span`
/// starts, even where the rate before it has no end.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "hourly_rate.evpack")]
#[component(no_ffi)]
pub struct HourlyRate {
    pub amount: i64,
    #[active_type(LWW)]
    pub currency: String,
}
