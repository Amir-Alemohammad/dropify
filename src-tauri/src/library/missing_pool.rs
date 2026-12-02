use std::collections::HashMap;

use super::TrackRow;
use crate::types::TrackId;

/// Missing tracks a scan may bring back, claimed in memory so each is restored at most once.
pub struct MissingPool {
    rows: HashMap<TrackId, TrackRow>,
}

impl MissingPool {
    pub fn new(rows: Vec<TrackRow>) -> Self {
        Self {
            rows: rows.into_iter().map(|row| (row.id, row)).collect(),
        }
    }

    /// The missing track that sat at this path, if any.
    pub fn take_by_path(&mut self, rel_path: &str) -> Option<TrackRow> {
        let id = self.rows.values().find(|r| r.rel_path == rel_path)?.id;
        self.rows.remove(&id)
    }

    /// The most recently missing track with this fingerprint, if any.
    pub fn take_by_fingerprint(&mut self, fingerprint: &str) -> Option<TrackRow> {
        let id = self
            .rows
            .values()
            .filter(|r| r.fingerprint == fingerprint)
            .max_by_key(|r| (r.missing_since, r.id))?
            .id;
        self.rows.remove(&id)
    }
}
