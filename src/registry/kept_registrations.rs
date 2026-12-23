use ankurah::Component;

/// Marks a station's registration summary. Each registration in the stream
/// carries `ForApplication` and `Registration`. The grant reference identifies
/// the authority whose status the station checks through event synchronization.
#[derive(Component, Debug, Clone, PartialEq)]
#[component(mint = "kept_registrations.evpack")]
#[component(no_ffi)]
pub struct KeptRegistrations {}
