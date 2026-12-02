use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;
use ankurah_commons::property::Timestamp;

use super::AttemptState;

/// Where a job stands: its latest attempt, which is accepted, sent or failed, when that attempt
/// began, and when it ended. The answer to a print, which a registry passes on to the caller that
/// sent the job, and what a station's journal and a registry's record of the job say of it. A
/// failed attempt has a `JobFailure` beside it, which says how it failed.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "job_attempt.evpack")]
#[component(no_ffi)]
pub struct JobAttempt {
    #[active_type(LWW)]
    pub state: AttemptState,
    /// When the latest attempt began.
    pub accepted: Timestamp,
    /// When the latest attempt ended. None while it has no outcome.
    #[active_type(LWW)]
    pub finished: Option<Timestamp>,
}
