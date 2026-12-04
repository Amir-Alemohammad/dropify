use std::sync::Arc;

use rusqlite::params;

use crate::db::Database;
use crate::errors::AppError;
use crate::types::TrackId;

/// Reads and writes `overrides` rows: what the user typed for a track's title and artist.
pub struct OverrideRepository {
    db: Arc<Database>,
}

impl OverrideRepository {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    /// Stores exactly these values for the track; a `None` field has no override. A row with
    /// neither field is removed, so an empty override never lingers.
    pub fn upsert(
        &self,
        track_id: TrackId,
        title: Option<&str>,
        artist: Option<&str>,
    ) -> Result<(), AppError> {
        if title.is_none() && artist.is_none() {
            return self.delete(track_id);
        }
        self.db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO overrides (track_id, title, artist) VALUES (?1, ?2, ?3) \
                 ON CONFLICT(track_id) DO UPDATE SET title = ?2, artist = ?3, \
                 written_to_file_at = NULL",
                params![track_id.0, title, artist],
            )?;
            Ok(())
        })
    }

    pub fn delete(&self, track_id: TrackId) -> Result<(), AppError> {
        self.db.with_conn(|conn| {
            conn.execute(
                "DELETE FROM overrides WHERE track_id = ?1",
                params![track_id.0],
            )?;
            Ok(())
        })
    }

    /// Records when the override was written into the file's tags (unix seconds).
    pub fn mark_written(&self, track_id: TrackId, now: i64) -> Result<(), AppError> {
        self.db.with_conn(|conn| {
            conn.execute(
                "UPDATE overrides SET written_to_file_at = ?1 WHERE track_id = ?2",
                params![now, track_id.0],
            )?;
            Ok(())
        })
    }
}
