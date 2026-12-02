use ankurah::property::Ref;
use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

use crate::devices::Device;

/// The printer or scale that a request, or a job, is for: a print's or a weigh's, and a station's
/// or a registry's record of the job.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "for_device.evpack")]
#[component(no_ffi)]
pub struct ForDevice {
    /// The device's `Device` record, which its own station made, so that its id names that
    /// station too.
    pub device: Ref<Device>,
}
