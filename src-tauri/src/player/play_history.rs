use std::sync::Arc;

use rusqlite::params;

use crate::db::Database;
use crate::errors::AppError;
use crate::library::Clock;
use crate::types::TrackId;

/// Records each play of a library track in the `plays` table (FR-005-15).
pub struct PlayHistory {
    db: Arc<Database>,
    clock: Arc<dyn Clock>,
}

impl PlayHistory {
    pub fn new(db: Arc<Database>, clock: Arc<dyn Clock>) -> Self {
        Self { db, clock }
    }

    /// Stores one play that ended or was skipped now; `completed` when enough of it was heard.
    pub fn record(&self, track_id: TrackId, completed: bool) -> Result<(), AppError> {
        let played_at = self.clock.now();
        self.db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO plays (track_id, played_at, completed) VALUES (?1, ?2, ?3)",
                params![track_id.0, played_at, completed],
            )?;
            Ok(())
        })
    }
}
