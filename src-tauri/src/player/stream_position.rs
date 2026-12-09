use crate::constants::timing::{NANOS_PER_MILLI, NANOS_PER_SECOND};

/// Where a decoded stream stands: the position it started from plus the frames handed out
/// since. Lets the decoder tell a clean end from a file cut short.
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct StreamPosition {
    origin_ms: u64,
    frames: u64,
}

impl StreamPosition {
    /// Starts counting again from `origin_ms`, after a seek.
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
        let ns = u128::from(self.frames) * NANOS_PER_SECOND / u128::from(sample_rate.max(1));
        self.origin_ms
            .saturating_add(u64::try_from(ns / NANOS_PER_MILLI).unwrap_or(u64::MAX))
    }
}
