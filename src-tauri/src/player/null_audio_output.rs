use std::sync::Arc;
use std::time::Instant;

use crossbeam_channel::Receiver;

use super::audio_output::AudioOutput;
use super::null_device::NullDevice;
use super::null_device_state::NullDeviceState;
use super::null_stream::NullStream;
use super::output_stream::OutputStream;
use crate::errors::AppError;

/// An output with no sound card, for tests: each tick of its fake clock renders one position
/// interval of audio by pulling samples from the queued sources as fast as they decode.
pub struct NullAudioOutput {
    ticks: Receiver<Instant>,
    state: Arc<NullDeviceState>,
}

impl NullAudioOutput {
    /// The output for the engine and the handle the test drives it with.
    pub fn new() -> (Self, NullDevice) {
        // Zero capacity: a tick is handed over only when the engine takes it, which keeps the
        // engine's work in the order the test asked for it.
        let (sender, ticks) = crossbeam_channel::bounded(0);
        let state = Arc::new(NullDeviceState::default());
        let device = NullDevice::new(sender, Arc::clone(&state));
        (Self { ticks, state }, device)
    }
}

impl AudioOutput for NullAudioOutput {
    fn open(&mut self) -> Result<Box<dyn OutputStream>, AppError> {
        self.state.record_open();
        Ok(Box::new(NullStream::new(Arc::clone(&self.state))))
    }

    fn ticker(&self) -> Receiver<Instant> {
        self.ticks.clone()
    }
}
