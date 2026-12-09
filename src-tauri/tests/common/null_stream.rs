use std::sync::Arc;
use std::time::Duration;

use dropify_lib::player::{OutputStream, TrackDecoder};

use super::null_device_state::NullDeviceState;

/// The engine's handle on the fake device's renderer; one interval is rendered per tick.
pub struct NullStream {
    state: Arc<NullDeviceState>,
}

impl NullStream {
    pub fn new(state: Arc<NullDeviceState>) -> Self {
        Self { state }
    }
}

impl OutputStream for NullStream {
    fn append(&mut self, source: TrackDecoder) {
        self.state.renderer().append(source);
    }

    fn play(&mut self) {
        self.state.renderer().set_playing(true);
    }

    fn pause(&mut self) {
        self.state.renderer().set_playing(false);
    }

    fn clear(&mut self) {
        self.state.renderer().clear();
    }

    fn set_amplitude(&mut self, amplitude: f32) {
        self.state.set_amplitude(amplitude);
    }

    fn position(&self) -> Duration {
        self.state.renderer().position()
    }

    fn queued(&self) -> usize {
        self.state.renderer().queued()
    }

    fn has_failed(&self) -> bool {
        self.state.has_failed()
    }

    fn on_tick(&mut self) {
        self.state.renderer().render_interval();
    }
}

impl Drop for NullStream {
    fn drop(&mut self) {
        let mut renderer = self.state.renderer();
        renderer.clear();
        renderer.set_playing(false);
        drop(renderer);
        self.state.record_close();
    }
}
