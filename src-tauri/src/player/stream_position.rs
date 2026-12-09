use super::time_math::TimeMath;

/// Where a decoded stream stands: the position it started from plus the frames consumed
/// since (yielded, skipped after a seek, or lost to a damaged packet). Lets the decoder tell a
/// clean end from a file cut short.
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct StreamPosition {
    origin_ms: u64,
    frames: u64,
}

impl StreamPosition {
    /// Starts counting again from where the stream actually landed after a seek.
    pub(super) fn restart_at(&mut self, origin_ms: u64) {
        *self = Self {
            origin_ms,
            frames: 0,
        };
    }

    pub(super) fn add_frames(&mut self, frames: u64) {
        self.frames = self.frames.saturating_add(frames);
    }

    pub(super) fn millis(&self, sample_rate: u32) -> u64 {
        self.origin_ms
            .saturating_add(TimeMath::frames_to_millis(self.frames, sample_rate))
    }
}
