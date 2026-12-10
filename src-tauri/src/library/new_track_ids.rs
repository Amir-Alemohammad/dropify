use std::collections::HashSet;

use crate::types::{Track, TrackId};

/// Which tracks one scan added (R93): present afterwards, not there before, and first seen
/// at or after the scan began. A restored or renamed track keeps its older `first_seen_at`.
pub struct NewTrackIds;

impl NewTrackIds {
    pub fn between(before: &[Track], after: &[Track], scan_started_at: i64) -> Vec<TrackId> {
        let known: HashSet<TrackId> = before.iter().map(|track| track.id).collect();
        after
            .iter()
            .filter(|track| !known.contains(&track.id) && track.first_seen_at >= scan_started_at)
            .map(|track| track.id)
            .collect()
    }
}
