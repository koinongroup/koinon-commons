use ankurah::Component;

/// Lists the registrations a server keeps for the authenticated station.
/// The response carries `KeptRegistrations`, with the shared application and grant
/// references for each registration. Authority withdrawal is learned through
/// ordinary synchronized `Closed` events on grants, not a separate notification.
/// A receiver must understand this operation.
#[derive(Component, Debug, Clone, PartialEq)]
#[component(mint = "do_list_registrations.evpack")]
#[component(no_ffi)]
#[component(must_understand)]
pub struct DoListRegistrations {}
