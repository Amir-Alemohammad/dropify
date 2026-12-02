use std::sync::Arc;

use rusqlite::{params, OptionalExtension, Params};

use super::TrackRow;
use crate::db::Database;
use crate::errors::AppError;
use crate::types::{FileEntry, TrackId, TrackMetadata};

/// Reads and writes `tracks` rows. Never touches the music files.
pub struct TrackRepository {
    db: Arc<Database>,
}

impl TrackRepository {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    /// Adds a newly found file; `now` (unix seconds) becomes its `first_seen_at`.
    pub fn insert(
        &self,
        entry: &FileEntry,
        fingerprint: &str,
        meta: &TrackMetadata,
        now: i64,
    ) -> Result<TrackId, AppError> {
        self.db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO tracks (rel_path, size, file_modified_at, fingerprint, format, \
                 duration_ms, bitrate, tag_title, tag_artist, tag_album, has_cover, \
                 guessed_title, guessed_artist, first_seen_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![
                    entry.rel_path,
                    entry.size as i64,
                    entry.modified_at,
                    fingerprint,
                    entry.format.as_db_str(),
                    meta.duration_ms as i64,
                    meta.bitrate,
                    meta.title,
                    meta.artist,
                    meta.album,
                    meta.has_cover,
                    meta.guessed_title,
                    meta.guessed_artist,
                    now,
                ],
            )?;
            Ok(TrackId(conn.last_insert_rowid()))
        })
    }

    /// Refreshes the file fields, fingerprint and tag values of a changed file. Overrides are kept.
    pub fn update_file(
        &self,
        id: TrackId,
        entry: &FileEntry,
        fingerprint: &str,
        meta: &TrackMetadata,
    ) -> Result<(), AppError> {
        self.db.with_conn(|conn| {
            conn.execute(
                "UPDATE tracks SET size = ?1, file_modified_at = ?2, format = ?3, \
                 duration_ms = ?4, bitrate = ?5, tag_title = ?6, tag_artist = ?7, \
                 tag_album = ?8, has_cover = ?9, guessed_title = ?10, guessed_artist = ?11, \
                 fingerprint = ?12 WHERE id = ?13",
                params![
                    entry.size as i64,
                    entry.modified_at,
                    entry.format.as_db_str(),
                    meta.duration_ms as i64,
                    meta.bitrate,
                    meta.title,
                    meta.artist,
                    meta.album,
                    meta.has_cover,
                    meta.guessed_title,
                    meta.guessed_artist,
                    fingerprint,
                    id.0,
                ],
            )?;
            Ok(())
        })
    }

    pub fn find_by_rel_path(&self, rel_path: &str) -> Result<Option<TrackRow>, AppError> {
        self.query_optional("WHERE t.rel_path = ?1", params![rel_path])
    }

    /// Missing tracks with this fingerprint: candidates for a moved or renamed file.
    pub fn find_missing_by_fingerprint(
        &self,
        fingerprint: &str,
    ) -> Result<Vec<TrackRow>, AppError> {
        self.query_all(
            "WHERE t.fingerprint = ?1 AND t.missing_since IS NOT NULL ORDER BY t.id",
            params![fingerprint],
        )
    }

    pub fn mark_missing(&self, ids: &[TrackId], now: i64) -> Result<(), AppError> {
        self.db.with_tx(|tx| {
            let mut stmt = tx.prepare(
                "UPDATE tracks SET missing_since = ?1 WHERE id = ?2 AND missing_since IS NULL",
            )?;
            for id in ids {
                stmt.execute(params![now, id.0])?;
            }
            Ok(())
        })
    }

    /// Brings a missing track back at its (possibly new) path, keeping its id.
    pub fn restore(&self, id: TrackId, entry: &FileEntry, _now: i64) -> Result<(), AppError> {
        self.db.with_conn(|conn| {
            conn.execute(
                "UPDATE tracks SET missing_since = NULL, rel_path = ?1, size = ?2, \
                 file_modified_at = ?3 WHERE id = ?4",
                params![entry.rel_path, entry.size as i64, entry.modified_at, id.0],
            )?;
            Ok(())
        })
    }

    /// Deletes tracks missing since before `cutoff` (unix seconds); their overrides go with
    /// them through the foreign key cascade (FR-002-7). Returns how many were removed.
    pub fn purge_missing_older_than(&self, cutoff: i64) -> Result<u32, AppError> {
        self.db.with_conn(|conn| {
            let removed = conn.execute(
                "DELETE FROM tracks WHERE missing_since IS NOT NULL AND missing_since < ?1",
                params![cutoff],
            )?;
            Ok(removed as u32)
        })
    }

    pub fn list_present(&self) -> Result<Vec<TrackRow>, AppError> {
        self.query_all("WHERE t.missing_since IS NULL ORDER BY t.id", [])
    }

    pub fn get(&self, id: TrackId) -> Result<Option<TrackRow>, AppError> {
        self.query_optional("WHERE t.id = ?1", params![id.0])
    }

    fn query_all(&self, clause: &str, params: impl Params) -> Result<Vec<TrackRow>, AppError> {
        self.db.with_conn(|conn| {
            let mut stmt = conn.prepare(&Self::sql(clause))?;
            let rows = stmt.query_map(params, TrackRow::from_row)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    fn query_optional(
        &self,
        clause: &str,
        params: impl Params,
    ) -> Result<Option<TrackRow>, AppError> {
        self.db.with_conn(|conn| {
            let mut stmt = conn.prepare(&Self::sql(clause))?;
            Ok(stmt.query_row(params, TrackRow::from_row).optional()?)
        })
    }

    fn sql(clause: &str) -> String {
        format!("{} {}", TrackRow::SELECT, clause)
    }
}
