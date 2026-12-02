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

    /// Takes the missing track at this path when it has this fingerprint.
    pub fn take_same_file(&mut self, rel_path: &str, fingerprint: &str) -> Option<TrackRow> {
        let id = self
            .id_at(rel_path)
            .filter(|id| self.rows[id].fingerprint == fingerprint)?;
        self.rows.remove(&id)
    }

    /// Takes the missing track that sat at this path, whatever its content.
    pub fn take_by_path(&mut self, rel_path: &str) -> Option<TrackRow> {
        let id = self.id_at(rel_path)?;
        self.rows.remove(&id)
    }

    /// Takes the most recently missing track with this fingerprint (ties: highest id).
    pub fn take_by_fingerprint(&mut self, fingerprint: &str) -> Option<TrackRow> {
        let id = self
            .rows
            .values()
            .filter(|r| r.fingerprint == fingerprint)
            .max_by_key(|r| (r.missing_since, r.id))?
            .id;
        self.rows.remove(&id)
    }

    /// Makes the missing track at this path give it up, so another file can take it.
    /// Returns the (id, placeholder path) to store; the track stays claimable by fingerprint.
    pub fn release_path(&mut self, rel_path: &str) -> Option<(TrackId, String)> {
        let id = self.id_at(rel_path)?;
        let row = self.rows.get_mut(&id)?;
        row.rel_path = row.released_path();
        Some((id, row.rel_path.clone()))
    }

    fn id_at(&self, rel_path: &str) -> Option<TrackId> {
        self.rows
            .values()
            .find(|r| r.rel_path == rel_path)
            .map(|r| r.id)
    }
}
