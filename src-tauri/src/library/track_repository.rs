use std::sync::Arc;

use rusqlite::{params, Connection, OptionalExtension, Params};

use super::{TrackRow, TrackWrite};
use crate::db::Database;
use crate::errors::AppError;
use crate::types::{AudioFormat, FileEntry, GuessedName, ScanReport, TrackId, TrackMetadata};

/// Reads and writes `tracks` rows. Never touches the music files.
pub struct TrackRepository {
    db: Arc<Database>,
}

impl TrackRepository {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    /// Adds a newly found file; `now` (unix seconds) becomes its `first_seen_at`. The scanner
    /// inserts through [`Self::apply`]; this single-file form is for the watcher's
    /// `scan_one` (spec 004).
    pub fn insert(
        &self,
        entry: &FileEntry,
        fingerprint: &str,
        meta: &TrackMetadata,
        now: i64,
    ) -> Result<TrackId, AppError> {
        self.db
            .with_conn(|conn| Self::insert_on(conn, entry, fingerprint, meta, now))
    }

    /// Refreshes the file fields, fingerprint and tag values of a changed file. Overrides are kept.
    pub fn update_file(
        &self,
        id: TrackId,
        entry: &FileEntry,
        fingerprint: &str,
        meta: &TrackMetadata,
    ) -> Result<(), AppError> {
        self.db
            .with_conn(|conn| Self::update_file_on(conn, id, entry, fingerprint, meta))
    }

    /// Applies many writes in one transaction (all or none), in order.
    pub fn apply(&self, writes: &[TrackWrite], now: i64) -> Result<(), AppError> {
        self.db.with_tx(|tx| {
            for write in writes {
                match write {
                    TrackWrite::Insert {
                        entry,
                        fingerprint,
                        meta,
                    } => {
                        Self::insert_on(tx, entry, fingerprint, meta, now)?;
                    }
                    TrackWrite::Update {
                        id,
                        entry,
                        fingerprint,
                        meta,
                    } => Self::update_file_on(tx, *id, entry, fingerprint, meta)?,
                    TrackWrite::Restore { id, entry } => Self::restore_on(tx, *id, entry)?,
                    TrackWrite::ReleasePath { id, new_path } => {
                        tx.execute(
                            "UPDATE tracks SET rel_path = ?1 WHERE id = ?2",
                            params![new_path, id.0],
                        )?;
                    }
                }
            }
            Ok(())
        })
    }

    /// The track at `rel_path`, present or missing. For the watcher's `scan_one` and
    /// `mark_missing_path` (spec 004).
    pub fn find_by_rel_path(&self, rel_path: &str) -> Result<Option<TrackRow>, AppError> {
        self.query_optional("WHERE t.rel_path = ?1", params![rel_path])
    }

    /// Missing tracks with this fingerprint: candidates for a moved or renamed file. The
    /// scanner matches through `MissingPool`; this is for the watcher's `scan_one` (spec 004).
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

    /// Brings a missing track back at its (possibly new) path, keeping its id. For the
    /// watcher's `scan_one` (spec 004); the scanner restores through [`Self::apply`].
    pub fn restore(&self, id: TrackId, entry: &FileEntry) -> Result<(), AppError> {
        self.db.with_conn(|conn| Self::restore_on(conn, id, entry))
    }

    /// Missing tracks, oldest `missing_since` first.
    pub fn list_missing(&self) -> Result<Vec<TrackRow>, AppError> {
        self.query_all(
            "WHERE t.missing_since IS NOT NULL ORDER BY t.missing_since, t.id",
            [],
        )
    }

    /// Stores one finished scan (unix seconds); `started_at` is when it began.
    pub fn record_scan(&self, started_at: i64, report: &ScanReport) -> Result<(), AppError> {
        self.db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO scans (started_at, finished_at, added, updated, missing, restored, \
                 total) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    started_at,
                    report.finished_at,
                    report.added,
                    report.updated,
                    report.missing,
                    report.restored,
                    report.total,
                ],
            )?;
            Ok(())
        })
    }

    /// When the latest recorded scan finished (unix seconds).
    pub fn last_scan_at(&self) -> Result<Option<i64>, AppError> {
        self.db.with_conn(|conn| {
            let latest: Option<i64> =
                conn.query_row("SELECT MAX(finished_at) FROM scans", [], |row| row.get(0))?;
            Ok(latest)
        })
    }

    /// When the latest recorded scan started (unix seconds).
    pub fn last_scan_started_at(&self) -> Result<Option<i64>, AppError> {
        self.db.with_conn(|conn| {
            let latest: Option<i64> =
                conn.query_row("SELECT MAX(started_at) FROM scans", [], |row| row.get(0))?;
            Ok(latest)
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

    pub fn count_present(&self) -> Result<u32, AppError> {
        self.db.with_conn(|conn| {
            Ok(conn.query_row(
                "SELECT COUNT(*) FROM tracks WHERE missing_since IS NULL",
                [],
                |row| row.get(0),
            )?)
        })
    }

    /// Present tracks per format, only formats that occur, ordered by format name.
    pub fn count_present_by_format(&self) -> Result<Vec<(AudioFormat, u32)>, AppError> {
        self.db.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT format, COUNT(*) FROM tracks WHERE missing_since IS NULL \
                 GROUP BY format ORDER BY format",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, u32>(1)?))
            })?;
            let mut counts = Vec::new();
            for row in rows {
                let (name, count) = row?;
                if let Some(format) = AudioFormat::from_db_str(&name) {
                    counts.push((format, count));
                }
            }
            Ok(counts)
        })
    }

    /// Distinct non-blank artist names of present tracks: tag artists plus override artists.
    pub fn distinct_present_artists(&self) -> Result<Vec<String>, AppError> {
        self.db.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT t.tag_artist FROM tracks t WHERE t.missing_since IS NULL \
                   AND TRIM(COALESCE(t.tag_artist, '')) <> '' \
                 UNION \
                 SELECT o.artist FROM overrides o JOIN tracks t ON t.id = o.track_id \
                   WHERE t.missing_since IS NULL AND TRIM(COALESCE(o.artist, '')) <> '' \
                 ORDER BY 1",
            )?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    /// Stores new guessed names, all in one transaction.
    pub fn update_guesses(&self, guesses: &[(TrackId, GuessedName)]) -> Result<(), AppError> {
        if guesses.is_empty() {
            return Ok(());
        }
        self.db.with_tx(|tx| {
            let mut stmt = tx.prepare(
                "UPDATE tracks SET guessed_title = ?1, guessed_artist = ?2 WHERE id = ?3",
            )?;
            for (id, guess) in guesses {
                stmt.execute(params![guess.title, guess.artist, id.0])?;
            }
            Ok(())
        })
    }

    /// Stores why the track failed to play, or clears it with `None`.
    pub fn set_last_error(&self, id: TrackId, reason: Option<&str>) -> Result<(), AppError> {
        self.db.with_conn(|conn| {
            conn.execute(
                "UPDATE tracks SET last_error = ?1 WHERE id = ?2",
                params![reason, id.0],
            )?;
            Ok(())
        })
    }

    pub fn get(&self, id: TrackId) -> Result<Option<TrackRow>, AppError> {
        self.query_optional("WHERE t.id = ?1", params![id.0])
    }

    fn insert_on(
        conn: &Connection,
        entry: &FileEntry,
        fingerprint: &str,
        meta: &TrackMetadata,
        now: i64,
    ) -> Result<TrackId, AppError> {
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
    }

    /// Stores a replaced file's new data. Its old play error no longer applies, so it is cleared.
    fn update_file_on(
        conn: &Connection,
        id: TrackId,
        entry: &FileEntry,
        fingerprint: &str,
        meta: &TrackMetadata,
    ) -> Result<(), AppError> {
        conn.execute(
            "UPDATE tracks SET size = ?1, file_modified_at = ?2, format = ?3, \
             duration_ms = ?4, bitrate = ?5, tag_title = ?6, tag_artist = ?7, \
             tag_album = ?8, has_cover = ?9, guessed_title = ?10, guessed_artist = ?11, \
             fingerprint = ?12, last_error = NULL WHERE id = ?13",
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
    }

    fn restore_on(conn: &Connection, id: TrackId, entry: &FileEntry) -> Result<(), AppError> {
        conn.execute(
            "UPDATE tracks SET missing_since = NULL, rel_path = ?1, size = ?2, \
             file_modified_at = ?3 WHERE id = ?4",
            params![entry.rel_path, entry.size as i64, entry.modified_at, id.0],
        )?;
        Ok(())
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
