use std::time::Duration;

/// Measures the longest run of silence between two stretches of sound, as heard at the
/// output. Silence before the first sound or after the last is not a gap.
#[derive(Debug, Default)]
pub(super) struct SilenceGapMeter {
    heard_sound: bool,
    pending: Duration,
    longest: Duration,
}

impl SilenceGapMeter {
    pub(super) fn sound(&mut self) {
        self.longest = self.longest.max(self.pending);
        self.pending = Duration::ZERO;
        self.heard_sound = true;
    }

    pub(super) fn silence(&mut self, length: Duration) {
        if self.heard_sound {
            self.pending += length;
        }
    }

    pub(super) fn longest(&self) -> Duration {
        self.longest
    }
}
