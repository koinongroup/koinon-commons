use ankurah::Component;
use ankurah_commons::envelope::{EntityRows, EnvelopeComponent};

/// The registrations a server keeps for a station, returned by `DoListRegistrations`.
/// Each row identifies a registration and carries `Registration`, `ForApplication`,
/// `StationAssignment` and `ScopeMember`. Grant withdrawal is represented by the
/// grant's ordinary `Closed` event, not by a separate retirement message.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "kept_registrations.evpack")]
#[component(no_ffi)]
pub struct KeptRegistrations {
    /// A row for each registration, in no particular order.
    #[active_type(LWW)]
    pub registrations: EntityRows,
}
