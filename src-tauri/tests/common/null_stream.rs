use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use dropify_lib::constants::timing::{NANOS_PER_SECOND, POSITION_EVENT_INTERVAL};
use dropify_lib::player::{OutputStream, TrackDecoder};
use rodio::Source;

use super::null_device_state::NullDeviceState;

/// Sample level at or below which a frame counts as silence.
const SILENCE_SAMPLE_LEVEL: f32 = 1e-4;

/// The stream of a [`super::null_audio_output::NullAudioOutput`]: plays queued sources back
/// to back into nothing, one position interval per tick, and reports silences to the shared meter.
pub struct NullStream {
    queue: VecDeque<TrackDecoder>,
    playing: bool,
    /// Frames rendered from the source at the front of the queue.
    front_frames: u64,
    /// Nanoseconds of the last tick too short for one more frame, carried to the next tick.
    carry_ns: u128,
    state: Arc<NullDeviceState>,
}

impl NullStream {
    pub fn new(state: Arc<NullDeviceState>) -> Self {
        Self {
            queue: VecDeque::new(),
            playing: false,
            front_frames: 0,
            carry_ns: 0,
            state,
        }
    }

    /// Renders `budget_ns` of output: queued sources in order, then silence.
    fn render(&mut self, mut budget_ns: u128) {
        while let Some(source) = self.queue.front() {
            let rate = u128::from(source.sample_rate().get());
            let affordable = budget_ns * rate / NANOS_PER_SECOND;
            if affordable == 0 {
                self.carry_ns = budget_ns;
                return;
            }
            let rendered = self.render_front(affordable);
            budget_ns -= rendered * NANOS_PER_SECOND / rate;
        }
        self.carry_ns = 0;
        self.state.gaps().silence(Self::nanos(budget_ns));
    }

    /// Renders up to `frames` frames of the front source, dropping it when it ends. Returns
    /// the frames rendered.
    fn render_front(&mut self, frames: u128) -> u128 {
        let Some(source) = self.queue.front_mut() else {
            return 0;
        };
        let frame_ns = NANOS_PER_SECOND / u128::from(source.sample_rate().get());
        let mut gaps = self.state.gaps();
        let mut rendered = 0;
        while rendered < frames {
            match Self::next_frame(source) {
                Some(true) => gaps.silence(Self::nanos(frame_ns)),
                Some(false) => gaps.sound(),
                None => break,
            }
            rendered += 1;
        }
        drop(gaps);
        self.front_frames += rendered as u64;
        if rendered < frames {
            self.drop_front();
        }
        rendered
    }

    /// Pulls one frame; `Some(true)` when every sample in it is silent, `None` at the end.
    fn next_frame(source: &mut TrackDecoder) -> Option<bool> {
        let channels = source.channels().get();
        let mut silent = true;
        for _ in 0..channels {
            silent &= source.next()?.abs() <= SILENCE_SAMPLE_LEVEL;
        }
        Some(silent)
    }

    fn nanos(nanos: u128) -> Duration {
        Duration::from_nanos(u64::try_from(nanos).unwrap_or(u64::MAX))
    }

    fn drop_front(&mut self) {
        self.queue.pop_front();
        self.front_frames = 0;
        self.state.set_queued(self.queue.len());
    }
}

impl OutputStream for NullStream {
    fn append(&mut self, source: TrackDecoder) {
        self.queue.push_back(source);
        self.state.set_queued(self.queue.len());
    }

    fn play(&mut self) {
        self.playing = true;
    }

    fn pause(&mut self) {
        self.playing = false;
    }

    fn clear(&mut self) {
        self.queue.clear();
        self.front_frames = 0;
        self.state.set_queued(0);
    }

    fn set_amplitude(&mut self, amplitude: f32) {
        self.state.set_amplitude(amplitude);
    }

    fn position(&self) -> Duration {
        let rate = self
            .queue
            .front()
            .map_or(1, |source| source.sample_rate().get());
        Self::nanos(u128::from(self.front_frames) * NANOS_PER_SECOND / u128::from(rate))
    }

    fn queued(&self) -> usize {
        self.queue.len()
    }

    fn has_failed(&self) -> bool {
        self.state.has_failed()
    }

    fn on_tick(&mut self) {
        if self.playing {
            self.render(POSITION_EVENT_INTERVAL.as_nanos() + self.carry_ns);
        }
    }
}

impl Drop for NullStream {
    fn drop(&mut self) {
        self.state.record_close();
    }
}
