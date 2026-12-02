use ankurah::property::Ref;
use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

use super::HostName;
use crate::name::Name;
use ankurah_commons::identity::Principal;

/// Discovery information for an application served by a registration server.
/// The server is itself an application principal. Its key comes from its owned
/// principal record; hosting information alone grants it no authority.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "hosting.evpack")]
#[component(no_ffi)]
#[envelope(must_understand)]
pub struct Hosting {
    /// The registration server's application principal.
    #[active_type(LWW)]
    pub registry: Ref<Principal>,
    /// What people call the application, such as "Acme": the name a station's question shows
    /// its person.
    #[active_type(LWW)]
    pub name: Name,
    /// The application's address, where its people log in: its host name alone, in the one form
    /// in which a host name is written, such as `acme.example.com`, so that a registry and a
    /// station write one address one way. A station compares it, as text, with the address its
    /// person typed, which it writes in that form first ([`HostName::from_typed`]), through the
    /// same parser. A hosting whose address is written any other way, or is an IP address, does
    /// not read.
    #[active_type(LWW)]
    pub address: HostName,
}
