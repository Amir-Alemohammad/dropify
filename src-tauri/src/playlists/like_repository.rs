use std::sync::Arc;

use rusqlite::{params, Connection, OptionalExtension};

use crate::db::Database;
use crate::errors::AppError;
use crate::library::Clock;
use crate::types::TrackId;

/// Reads and writes `likes` rows. A like belongs to the track, so it survives the track
/// being marked missing and is there again when the file returns.
pub struct LikeRepository {
    db: Arc<Database>,
    clock: Arc<dyn Clock>,
}

impl LikeRepository {
    pub fn new(db: Arc<Database>, clock: Arc<dyn Clock>) -> Self {
        Self { db, clock }
    }

    /// Flips the like and returns whether the track is liked afterwards.
    pub fn toggle(&self, id: TrackId) -> Result<bool, AppError> {
        let now = self.clock.now();
        self.db.with_tx(|tx| {
            if Self::remove(tx, id)? {
                return Ok(false);
            }
            tx.execute(
                "INSERT INTO likes (track_id, liked_at) VALUES (?1, ?2)",
                params![id.0, now],
            )?;
            Ok(true)
        })
    }

    pub fn is_liked(&self, id: TrackId) -> Result<bool, AppError> {
        self.db.with_conn(|conn| {
            Ok(conn.query_row(
                "SELECT EXISTS (SELECT 1 FROM likes WHERE track_id = ?1)",
                params![id.0],
                |row| row.get(0),
            )?)
        })
    }

    /// When the track was liked (unix seconds), or `None` if it is not liked.
    pub fn liked_at(&self, id: TrackId) -> Result<Option<i64>, AppError> {
        self.db.with_conn(|conn| {
            Ok(conn
                .query_row(
                    "SELECT liked_at FROM likes WHERE track_id = ?1",
                    params![id.0],
                    |row| row.get(0),
                )
                .optional()?)
        })
    }

    /// Every liked track id, most recently liked first.
    pub fn liked_ids_newest_first(&self) -> Result<Vec<TrackId>, AppError> {
        self.db.with_conn(|conn| {
            let mut stmt =
                conn.prepare("SELECT track_id FROM likes ORDER BY liked_at DESC, rowid DESC")?;
            let ids = stmt
                .query_map([], |row| row.get::<_, i64>(0).map(TrackId))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(ids)
        })
    }

    fn remove(conn: &Connection, id: TrackId) -> Result<bool, AppError> {
        let removed = conn.execute("DELETE FROM likes WHERE track_id = ?1", params![id.0])?;
        Ok(removed > 0)
    }
}
