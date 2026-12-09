use std::collections::VecDeque;
use std::time::Duration;

use dropify_lib::constants::timing::{NANOS_PER_SECOND, POSITION_EVENT_INTERVAL};
use dropify_lib::player::TrackDecoder;
use rodio::Source;

use super::silence_gap_meter::SilenceGapMeter;

/// Sample level at or below which a frame counts as silence.
const SILENCE_SAMPLE_LEVEL: f32 = 1e-4;

/// The fake device's audio callback: plays queued sources back to back into nothing and
/// measures the silences. Shared between the engine's stream and the test, so a test can
/// render between engine ticks as a real callback does.
#[derive(Default)]
pub struct NullRenderer {
    queue: VecDeque<TrackDecoder>,
    playing: bool,
    /// Frames rendered from the source at the front of the queue.
    front_frames: u64,
    /// Nanoseconds of the last interval too short for one more frame, carried to the next.
    carry_ns: u128,
    gaps: SilenceGapMeter,
}

impl NullRenderer {
    pub fn append(&mut self, source: TrackDecoder) {
        self.queue.push_back(source);
    }

    pub fn set_playing(&mut self, playing: bool) {
        self.playing = playing;
    }

    pub fn clear(&mut self) {
        self.queue.clear();
        self.front_frames = 0;
    }

    pub fn queued(&self) -> usize {
        self.queue.len()
    }

    pub fn position(&self) -> Duration {
        let rate = self
            .queue
            .front()
            .map_or(1, |source| source.sample_rate().get());
        Self::nanos(u128::from(self.front_frames) * NANOS_PER_SECOND / u128::from(rate))
    }

    pub fn longest_gap(&self) -> Duration {
        self.gaps.longest()
    }

    /// Renders one position interval while playing.
    pub fn render_interval(&mut self) {
        if self.playing {
            self.render(POSITION_EVENT_INTERVAL.as_nanos() + self.carry_ns);
        }
    }

    /// Plays the front source to its end, then `then` of what follows.
    pub fn finish_front_then(&mut self, then: Duration) {
        self.render_front(u128::MAX);
        self.render(then.as_nanos());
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
        self.gaps.silence(Self::nanos(budget_ns));
    }

    /// Renders up to `frames` frames of the front source, dropping it when it ends. Returns
    /// the frames rendered.
    fn render_front(&mut self, frames: u128) -> u128 {
        let Some(source) = self.queue.front_mut() else {
            return 0;
        };
        let frame_ns = NANOS_PER_SECOND / u128::from(source.sample_rate().get());
        let mut rendered = 0;
        while rendered < frames {
            match Self::next_frame(source) {
                Some(true) => self.gaps.silence(Self::nanos(frame_ns)),
                Some(false) => self.gaps.sound(),
                None => break,
            }
            rendered += 1;
        }
        self.front_frames += rendered as u64;
        if rendered < frames {
            self.queue.pop_front();
            self.front_frames = 0;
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
}
