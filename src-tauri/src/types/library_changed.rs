use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Track, TrackId};

/// What changed in the library (`library:changed`): tracks to add or replace, and ids to drop.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/types/generated/")]
pub struct LibraryChanged {
    pub changed: Vec<Track>,
    pub removed: Vec<TrackId>,
}

impl LibraryChanged {
    /// Everything in `tracks` as changed, nothing removed (the first load).
    pub fn all(tracks: Vec<Track>) -> Self {
        Self {
            changed: tracks,
            removed: Vec::new(),
        }
    }

    /// Tracks of `after` that are new or differ from `before`, and ids only in `before`.
    pub fn between(before: &[Track], after: &[Track]) -> Self {
        let old: HashMap<TrackId, &Track> = before.iter().map(|t| (t.id, t)).collect();
        let kept: HashSet<TrackId> = after.iter().map(|t| t.id).collect();
        Self {
            changed: after
                .iter()
                .filter(|track| old.get(&track.id) != Some(track))
                .cloned()
                .collect(),
            removed: before
                .iter()
                .map(|track| track.id)
                .filter(|id| !kept.contains(id))
                .collect(),
        }
    }

    /// Whether the track `id` was changed or removed.
    pub fn touches(&self, id: TrackId) -> bool {
        self.changed.iter().any(|track| track.id == id) || self.removed.contains(&id)
    }

    pub fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.removed.is_empty()
    }
}
