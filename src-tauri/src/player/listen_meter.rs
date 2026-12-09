use crate::constants::limits::COMPLETED_PLAY_RATIO;
use crate::constants::timing::LISTEN_STEP_MAX;

/// How much of the current track was really heard, from the engine's position reports. A
/// jump (a seek, or a track change the player had not seen yet) is not time heard, so seeking
/// to the end never makes a completed play (FR-005-15).
#[derive(Debug, Default)]
pub(super) struct ListenMeter {
    heard_ms: u64,
    /// The last position heard from; `None` after a seek until the next report.
    last_ms: Option<u64>,
}

impl ListenMeter {
    /// A meter for a track starting at `position_ms`.
    pub(super) fn starting_at(position_ms: u64) -> Self {
        Self {
            heard_ms: 0,
            last_ms: Some(position_ms),
        }
    }

    /// Counts the step from the last position to `position_ms` when it is a short step
    /// forward.
    pub(super) fn hear(&mut self, position_ms: u64) {
        if let Some(last_ms) = self.last_ms {
            let step_ms = position_ms.saturating_sub(last_ms);
            if position_ms > last_ms && u128::from(step_ms) <= LISTEN_STEP_MAX.as_millis() {
                self.heard_ms += step_ms;
            }
        }
        self.last_ms = Some(position_ms);
    }

    /// The position moved by a seek: the next report starts a new stretch.
    pub(super) fn jump(&mut self) {
        self.last_ms = None;
    }

    pub(super) fn heard_anything(&self) -> bool {
        self.heard_ms > 0
    }

    /// True when at least the completed ratio of `duration_ms` was heard.
    pub(super) fn is_complete(&self, duration_ms: u64) -> bool {
        duration_ms > 0 && self.heard_ms as f64 >= duration_ms as f64 * COMPLETED_PLAY_RATIO
    }
}
