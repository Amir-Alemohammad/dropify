use crate::constants::mpris::MPRIS_SEEK_TOLERANCE_MS;
use crate::types::{PlayerState, TrackId};

/// Tells a seek from normal playback: a new player state on the same track whose position
/// jumps away from the last one heard. MPRIS clients learn of seeks only from `Seeked`.
#[derive(Debug, Default)]
pub struct SeekDetector {
    last: Option<HeardPosition>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HeardPosition {
    current: Option<TrackId>,
    duration_ms: u64,
    position_ms: u64,
}

impl SeekDetector {
    pub fn new() -> Self {
        Self::default()
    }

    /// Follows a new player state; returns the new position when it was a seek.
    pub fn state(&mut self, state: &PlayerState) -> Option<u64> {
        let heard = HeardPosition {
            current: state.current,
            duration_ms: state.duration_ms,
            position_ms: state.position_ms,
        };
        let seeked = self.last.is_some_and(|last| Self::jumped(last, heard));
        self.last = Some(heard);
        seeked.then_some(state.position_ms)
    }

    /// Follows the position the player reports while playing.
    pub fn position(&mut self, position_ms: u64) {
        if let Some(last) = &mut self.last {
            last.position_ms = position_ms;
        }
    }

    fn jumped(last: HeardPosition, now: HeardPosition) -> bool {
        last.current == now.current
            && last.duration_ms == now.duration_ms
            && last.position_ms.abs_diff(now.position_ms) > MPRIS_SEEK_TOLERANCE_MS
    }
}
