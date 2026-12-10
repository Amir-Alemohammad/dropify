use std::sync::Arc;

use rusqlite::{params, Row};
use tracing::warn;

use crate::db::Database;
use crate::errors::AppError;
use crate::types::{PlayContext, RepeatMode, SavedSession, TrackId};

/// The last playback session in the library database: one row, written on quit and now and
/// then while playing, read once at start (FR-005-16). The volume and mute are also written on
/// their own soon after they change, with or without a track (R105, R106).
pub struct PlayerStateStore {
    db: Arc<Database>,
}

/// The stored row before its JSON columns are read.
struct StoredRow {
    current_track_id: Option<i64>,
    position_ms: i64,
    context_json: String,
    up_next_json: String,
    order_json: String,
    order_cursor: Option<i64>,
    shuffle: bool,
    repeat: String,
    volume: u8,
    muted: bool,
}

impl PlayerStateStore {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    /// Replaces the saved session.
    pub fn save(&self, session: &SavedSession) -> Result<(), AppError> {
        self.upsert(session, "OR REPLACE", "")
    }

    /// Stores only the volume and mute, keeping any saved track and queue; with no row yet,
    /// one with no track is created (R106).
    pub fn save_volume(&self, volume: u8, muted: bool) -> Result<(), AppError> {
        self.upsert(
            &SavedSession::volume_only(volume, muted),
            "",
            " ON CONFLICT(id) DO UPDATE SET volume = excluded.volume, \
             muted = excluded.muted, saved_at = excluded.saved_at",
        )
    }

    /// Writes the one row from `session`: `or` picks the conflict rule of the insert, and
    /// `on_conflict` is an upsert clause that keeps the columns it does not set.
    fn upsert(&self, session: &SavedSession, or: &str, on_conflict: &str) -> Result<(), AppError> {
        let context_json = Self::to_json(&session.context)?;
        let up_next_json = Self::to_json(&session.up_next)?;
        let order_json = Self::to_json(&session.order)?;
        let repeat = Self::to_json(&session.repeat)?;
        let sql = format!(
            "INSERT {or} INTO player_state (id, current_track_id, position_ms, \
             context_json, up_next_json, order_json, order_cursor, shuffle, repeat, volume, \
             muted, saved_at) \
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, strftime('%s', 'now')){on_conflict}"
        );
        self.db.with_conn(|conn| {
            conn.execute(
                &sql,
                params![
                    session.current_track_id.map(|id| id.0),
                    session.position_ms as i64,
                    context_json,
                    up_next_json,
                    order_json,
                    session.order_cursor.map(|index| index as i64),
                    session.shuffle,
                    repeat,
                    session.volume,
                    session.muted,
                ],
            )?;
            Ok(())
        })
    }

    /// The saved session. Nothing when none was saved, or when the row cannot be read: that
    /// is logged and the player starts empty.
    pub fn load(&self) -> Option<SavedSession> {
        let row = match self.read_row() {
            Ok(row) => row?,
            Err(error) => {
                warn!(%error, "cannot read the saved player session");
                return None;
            }
        };
        match Self::parse(row) {
            Ok(session) => Some(session),
            Err(error) => {
                warn!(%error, "ignoring the corrupt saved player session");
                None
            }
        }
    }

    fn read_row(&self) -> Result<Option<StoredRow>, AppError> {
        self.db.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT current_track_id, position_ms, context_json, up_next_json, order_json, \
                 order_cursor, shuffle, repeat, volume, muted FROM player_state WHERE id = 1",
            )?;
            let mut rows = stmt.query_map([], Self::stored_row)?;
            Ok(rows.next().transpose()?)
        })
    }

    fn stored_row(row: &Row<'_>) -> rusqlite::Result<StoredRow> {
        Ok(StoredRow {
            current_track_id: row.get(0)?,
            position_ms: row.get(1)?,
            context_json: row.get(2)?,
            up_next_json: row.get(3)?,
            order_json: row.get(4)?,
            order_cursor: row.get(5)?,
            shuffle: row.get(6)?,
            repeat: row.get(7)?,
            volume: row.get(8)?,
            muted: row.get(9)?,
        })
    }

    fn parse(row: StoredRow) -> Result<SavedSession, serde_json::Error> {
        let context: PlayContext = serde_json::from_str(&row.context_json)?;
        let up_next: Vec<TrackId> = serde_json::from_str(&row.up_next_json)?;
        let order: Vec<TrackId> = serde_json::from_str(&row.order_json)?;
        let repeat: RepeatMode = serde_json::from_str(&row.repeat)?;
        Ok(SavedSession {
            current_track_id: row.current_track_id.map(TrackId),
            position_ms: row.position_ms.max(0) as u64,
            context,
            up_next,
            order,
            order_cursor: row
                .order_cursor
                .and_then(|index| usize::try_from(index).ok()),
            shuffle: row.shuffle,
            repeat,
            volume: row.volume,
            muted: row.muted,
        })
    }

    fn to_json<T: serde::Serialize>(value: &T) -> Result<String, AppError> {
        serde_json::to_string(value).map_err(|error| AppError::Internal(error.to_string()))
    }
}
