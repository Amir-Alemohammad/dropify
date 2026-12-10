use std::collections::HashSet;
use std::time::Duration;

use crate::types::TrackId;

/// The ids collected since the first one of a burst of downloads, in arrival order.
pub struct NewTrackGroup {
    started_at_ms: u64,
    ids: Vec<TrackId>,
    seen: HashSet<TrackId>,
}

impl NewTrackGroup {
    pub fn new(started_at_ms: u64) -> Self {
        Self {
            started_at_ms,
            ids: Vec::new(),
            seen: HashSet::new(),
        }
    }

    /// Adds the ids not already in the group.
    pub fn add(&mut self, ids: impl IntoIterator<Item = TrackId>) {
        for id in ids {
            if self.seen.insert(id) {
                self.ids.push(id);
            }
        }
    }

    /// True once `window` has passed since the group began.
    pub fn is_due(&self, now_ms: u64, window: Duration) -> bool {
        now_ms.saturating_sub(self.started_at_ms) >= window.as_millis() as u64
    }

    pub fn into_ids(self) -> Vec<TrackId> {
        self.ids
    }
}
