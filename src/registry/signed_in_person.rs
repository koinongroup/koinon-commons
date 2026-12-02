use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

/// Who signed in, as their ID token names them: for the station to show the person whose yes it
/// asks for, and to record who said it. A token may give neither a name nor an address, which is
/// why the Ankurah Commons' `Principal`, whose handle and name are required, does not say it; the
/// station makes a principal for the person from this.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "signed_in_person.evpack")]
#[component(no_ffi)]
pub struct SignedInPerson {
    /// The token's `name`. None when the provider gave none.
    #[active_type(LWW)]
    pub name: Option<String>,
    /// The token's `email`. None when the provider gave none.
    #[active_type(LWW)]
    pub email: Option<String>,
}
