use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::Sender;

use super::null_device_state::NullDeviceState;

/// The test's side of a [`super::null_audio_output::NullAudioOutput`]: moves its fake clock,
/// breaks the device and reads what it rendered.
pub struct NullDevice {
    ticks: Sender<Instant>,
    state: Arc<NullDeviceState>,
}

impl NullDevice {
    pub fn new(ticks: Sender<Instant>, state: Arc<NullDeviceState>) -> Self {
        Self { ticks, state }
    }

    /// Advances the fake clock by one position interval. Returns once the engine has taken
    /// the tick, which it does after every command sent before it; the tick's own work may
    /// still be running.
    pub fn tick(&self) {
        self.ticks
            .send(Instant::now())
            .expect("the audio engine thread is running");
    }

    /// Makes the open stream report a device error, as an unplugged headset does.
    pub fn fail(&self) {
        self.state.fail();
    }

    /// While true, opening the device fails, as when no output exists.
    pub fn refuse_opens(&self, refusing: bool) {
        self.state.set_refusing(refusing);
    }

    /// How many times the engine opened the device.
    pub fn opens(&self) -> usize {
        self.state.opens()
    }

    pub fn is_open(&self) -> bool {
        self.state.is_open()
    }

    /// Sources queued on the open stream, the one playing included.
    pub fn queued(&self) -> usize {
        self.state.queued()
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
