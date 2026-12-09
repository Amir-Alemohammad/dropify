use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::Sender;

use super::null_device_state::NullDeviceState;

/// The test's side of a [`super::NullAudioOutput`]: moves its fake clock, breaks the device
/// and reads what it rendered.
pub struct NullDevice {
    ticks: Sender<Instant>,
    state: Arc<NullDeviceState>,
}

impl NullDevice {
    pub(super) fn new(ticks: Sender<Instant>, state: Arc<NullDeviceState>) -> Self {
        Self { ticks, state }
    }

    /// Advances the fake clock by one position interval. Returns once the engine has taken
    /// the tick, after every command sent before it.
    pub fn tick(&self) {
        self.ticks
            .send(Instant::now())
            .expect("the audio engine thread is running");
    }

    /// Makes the open stream report a device error, as an unplugged headset does.
    pub fn fail(&self) {
        self.state.fail();
    }

    /// How many times the engine opened the device.
    pub fn opens(&self) -> usize {
        self.state.opens()
    }

    /// The amplitude the engine last set on the open stream.
    pub fn amplitude(&self) -> f32 {
        self.state.amplitude()
    }

    /// The longest silence heard between two stretches of sound.
    pub fn longest_gap(&self) -> Duration {
        self.state.gaps().longest()
    }
}
