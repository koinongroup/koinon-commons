use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

/// Lists the devices the requesting application's grant permits it to use.
/// The receiver validates the grant, its parent chain, expiry and closure against
/// its local records before selecting devices. A grant naming no target permits
/// no device; naming a station reaches its devices only where that grant's policy
/// explicitly gives that meaning.
///
/// The response carries `DeviceListing`. No document attachment follows.
/// A receiver must understand this operation.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "do_list_devices.evpack")]
#[component(no_ffi)]
#[envelope(must_understand)]
pub struct DoListDevices {}
