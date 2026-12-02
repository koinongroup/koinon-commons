use ankurah::{property::Ref, Component};
use ankurah_commons::{authority::Grant, envelope::EnvelopeComponent};

/// The shared grant a request or record names. Naming it establishes no authority:
/// the receiver validates the grant and its parent chain against its local records.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "for_grant.evpack")]
#[component(no_ffi)]
#[envelope(must_understand)]
pub struct ForGrant {
    pub grant: Ref<Grant>,
}
