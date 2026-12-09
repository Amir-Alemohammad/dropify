use std::collections::HashSet;
use std::sync::Arc;

use rusqlite::{params, Connection};

use super::{PlaylistEntry, PlaylistRow};
use crate::db::Database;
use crate::errors::AppError;
use crate::types::{AddResult, TrackId};

/// Reads and writes `playlists` and `playlist_items`. Positions stay dense from 0 in both;
/// every reorder runs in one transaction and goes through negative temporary positions so
/// the `(playlist_id, position)` key never collides (R89). Never touches `tracks`.
pub struct PlaylistRepository {
    db: Arc<Database>,
}

impl PlaylistRepository {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    /// Adds a playlist at the end of the sidebar and returns its id.
    pub fn create(&self, name: &str, now: i64) -> Result<i64, AppError> {
        self.db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO playlists (name, created_at, position) VALUES (?1, ?2, \
                 (SELECT COALESCE(MAX(position) + 1, 0) FROM playlists))",
                params![name, now],
            )?;
            Ok(conn.last_insert_rowid())
        })
    }

    pub fn rename(&self, id: i64, name: &str) -> Result<(), AppError> {
        self.db.with_conn(|conn| {
            let changed = conn.execute(
                "UPDATE playlists SET name = ?1 WHERE id = ?2",
                params![name, id],
            )?;
            Self::require_found(changed, id)
        })
    }

    /// Removes the playlist and its items (foreign key cascade), then closes the gap in the
    /// sidebar order.
    pub fn delete(&self, id: i64) -> Result<(), AppError> {
        self.db.with_tx(|tx| {
            let changed = tx.execute("DELETE FROM playlists WHERE id = ?1", params![id])?;
            Self::require_found(changed, id)?;
            let ids = Self::playlist_ids(tx)?;
            Self::number_playlists(tx, &ids)
        })
    }

    /// Every playlist in sidebar order.
    pub fn list(&self) -> Result<Vec<PlaylistRow>, AppError> {
        self.db.with_conn(|conn| {
            let mut stmt =
                conn.prepare("SELECT id, name, position FROM playlists ORDER BY position")?;
            let rows = stmt.query_map([], |row| {
                Ok(PlaylistRow {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    position: row.get(2)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    /// The items of one playlist in order, present or not.
    pub fn items(&self, playlist_id: i64) -> Result<Vec<PlaylistEntry>, AppError> {
        self.db.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT i.track_id, t.missing_since IS NULL FROM playlist_items i \
                 JOIN tracks t ON t.id = i.track_id WHERE i.playlist_id = ?1 \
                 ORDER BY i.position",
            )?;
            let rows = stmt.query_map(params![playlist_id], |row| {
                Ok(PlaylistEntry {
                    track_id: TrackId(row.get(0)?),
                    present: row.get(1)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    /// Appends `ids` in order. Without `allow_duplicates`, a track the playlist already has
    /// (or that appears twice in `ids`) is skipped and counted. The playlist and every
    /// track must exist, and tracks must be present.
    pub fn append(
        &self,
        playlist_id: i64,
        ids: &[TrackId],
        allow_duplicates: bool,
    ) -> Result<AddResult, AppError> {
        self.db.with_tx(|tx| {
            Self::require_playlist(tx, playlist_id)?;
            let mut next = Self::next_position(tx, playlist_id)?;
            let mut seen = Self::track_ids_of(tx, playlist_id)?;
            let mut result = AddResult::default();
            for id in ids {
                Self::require_present_track(tx, *id)?;
                if !seen.insert(*id) && !allow_duplicates {
                    result.skipped_duplicates += 1;
                    continue;
                }
                tx.execute(
                    "INSERT INTO playlist_items (playlist_id, track_id, position) \
                     VALUES (?1, ?2, ?3)",
                    params![playlist_id, id.0, next],
                )?;
                next += 1;
                result.added += 1;
            }
            Ok(result)
        })
    }

    /// Removes the `index`-th present item (missing tracks' rows are not counted); later
    /// items move up one.
    pub fn remove_present_at(&self, playlist_id: i64, index: u32) -> Result<(), AppError> {
        self.db.with_tx(|tx| {
            let mut rows = Self::item_rows(tx, playlist_id)?;
            let at = Self::nth_present(&rows, index)?;
            let (removed, _) = rows.remove(at);
            tx.execute(
                "DELETE FROM playlist_items WHERE rowid = ?1",
                params![removed],
            )?;
            Self::number_items(tx, playlist_id, &rows)
        })
    }

    /// Moves the `from`-th present item so it ends up as the `to`-th; the items between
    /// shift by one and hidden rows keep their order among the others.
    pub fn move_present(&self, playlist_id: i64, from: u32, to: u32) -> Result<(), AppError> {
        self.db.with_tx(|tx| {
            let mut rows = Self::item_rows(tx, playlist_id)?;
            let from = Self::nth_present(&rows, from)?;
            let to = Self::nth_present(&rows, to)?;
            let moved = rows.remove(from);
            rows.insert(to, moved);
            Self::number_items(tx, playlist_id, &rows)
        })
    }

    /// Moves the playlist at sidebar position `from` so it ends up at `to`.
    pub fn move_playlist(&self, from: u32, to: u32) -> Result<(), AppError> {
        self.db.with_tx(|tx| {
            let mut ids = Self::playlist_ids(tx)?;
            Self::require_position(&ids, from)?;
            Self::require_position(&ids, to)?;
            let moved = ids.remove(from as usize);
            ids.insert(to as usize, moved);
            Self::number_playlists(tx, &ids)
        })
    }

    /// Rewrites the positions of the playlist's rows to 0.. in the order of `rows`: first
    /// every row goes to a negative position, so no write meets another row's position.
    fn number_items(
        tx: &Connection,
        playlist_id: i64,
        rows: &[(i64, bool)],
    ) -> Result<(), AppError> {
        tx.execute(
            "UPDATE playlist_items SET position = -position - 1 WHERE playlist_id = ?1",
            params![playlist_id],
        )?;
        let mut stmt = tx.prepare("UPDATE playlist_items SET position = ?1 WHERE rowid = ?2")?;
        for (position, (rowid, _)) in rows.iter().enumerate() {
            stmt.execute(params![position as i64, rowid])?;
        }
        Ok(())
    }

    fn number_playlists(tx: &Connection, ids: &[i64]) -> Result<(), AppError> {
        let mut stmt = tx.prepare("UPDATE playlists SET position = ?1 WHERE id = ?2")?;
        for (position, id) in ids.iter().enumerate() {
            stmt.execute(params![position as i64, id])?;
        }
        Ok(())
    }

    /// `(rowid, present)` of every item in order.
    fn item_rows(tx: &Connection, playlist_id: i64) -> Result<Vec<(i64, bool)>, AppError> {
        let mut stmt = tx.prepare(
            "SELECT i.rowid, t.missing_since IS NULL FROM playlist_items i \
             JOIN tracks t ON t.id = i.track_id WHERE i.playlist_id = ?1 \
             ORDER BY i.position",
        )?;
        let rows = stmt.query_map(params![playlist_id], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Where in `rows` the `index`-th present item sits.
    fn nth_present(rows: &[(i64, bool)], index: u32) -> Result<usize, AppError> {
        rows.iter()
            .enumerate()
            .filter(|(_, (_, present))| *present)
            .nth(index as usize)
            .map(|(at, _)| at)
            .ok_or_else(|| AppError::InvalidInput(format!("index {index} is outside the list")))
    }

    fn playlist_ids(tx: &Connection) -> Result<Vec<i64>, AppError> {
        let mut stmt = tx.prepare("SELECT id FROM playlists ORDER BY position")?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn track_ids_of(tx: &Connection, playlist_id: i64) -> Result<HashSet<TrackId>, AppError> {
        let mut stmt = tx.prepare("SELECT track_id FROM playlist_items WHERE playlist_id = ?1")?;
        let rows = stmt.query_map(params![playlist_id], |row| row.get(0).map(TrackId))?;
        Ok(rows.collect::<Result<HashSet<_>, _>>()?)
    }

    fn next_position(tx: &Connection, playlist_id: i64) -> Result<i64, AppError> {
        Ok(tx.query_row(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM playlist_items WHERE playlist_id = ?1",
            params![playlist_id],
            |row| row.get(0),
        )?)
    }

    fn require_playlist(tx: &Connection, id: i64) -> Result<(), AppError> {
        let found: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM playlists WHERE id = ?1)",
            params![id],
            |row| row.get(0),
        )?;
        if found {
            return Ok(());
        }
        Err(AppError::NotFound(format!("playlist {id}")))
    }

    fn require_present_track(tx: &Connection, id: TrackId) -> Result<(), AppError> {
        let present: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM tracks WHERE id = ?1 AND missing_since IS NULL)",
            params![id.0],
            |row| row.get(0),
        )?;
        if present {
            return Ok(());
        }
        Err(AppError::NotFound(format!("track {}", id.0)))
    }

    fn require_position<T>(items: &[T], position: u32) -> Result<(), AppError> {
        if (position as usize) < items.len() {
            return Ok(());
        }
        Err(AppError::InvalidInput(format!(
            "position {position} is outside the list"
        )))
    }

    fn require_found(changed: usize, id: i64) -> Result<(), AppError> {
        if changed == 0 {
            return Err(AppError::NotFound(format!("playlist {id}")));
        }
        Ok(())
    }
}
