use ankurah::{property::Ref, Component};
use ankurah_commons::{authority::Grant, envelope::EnvelopeComponent, property::Timestamp};

/// A registration's shared grant and the time the registration was established.
/// `ForApplication`, `StationAssignment` and `ScopeMember` identify the participants
/// and the scope served. Authority comes from validating the grant, including its
/// parent chain and any `Closed` or `Expiry` components, not from this timestamp.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "registration.evpack")]
#[component(no_ffi)]
#[envelope(must_understand)]
pub struct Registration {
    pub grant: Ref<Grant>,
    pub registered: Timestamp,
}
