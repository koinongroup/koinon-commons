use ankurah::property::Ref;
use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

use ankurah_commons::identity::Principal;

/// The application a record or request concerns, by its shared principal record.
/// The receiver requires kind `Application` and validates the principal's current
/// key ownership; a key does not stand in for the application's entity ID.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "for_application.evpack")]
#[component(no_ffi)]
#[envelope(must_understand)]
pub struct ForApplication {
    #[active_type(LWW)]
    pub application: Ref<Principal>,
}
