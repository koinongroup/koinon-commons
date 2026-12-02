use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

/// What a person sees of a job in a list: what its sender called it, and who asked for it, both
/// in the sender's own terms and never checked, since a station acts on nothing they say. A sender
/// with nothing to call a job leaves this out, and the station lists the job by its id.
// OPEN: whether a station takes a print without a label, where Pylon 0.1.0 requires a name on
// every print. Lean: it does, and lists the job by its id.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "job_label.evpack")]
#[component(no_ffi)]
pub struct JobLabel {
    /// What the sender called the job, such as "Order 1001".
    #[active_type(LWW)]
    pub name: String,
    /// Who asked for the job, such as a user of the sender's own system.
    #[active_type(LWW)]
    pub asked_by: Option<String>,
}
