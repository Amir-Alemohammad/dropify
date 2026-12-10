use rusqlite::Row;

use crate::types::{AudioFormat, FileStamp, TrackId};

/// One `tracks` row joined with its `overrides` row. Internal: never sent to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackRow {
    pub id: TrackId,
    pub rel_path: String,
    pub size: u64,
    /// Milliseconds since the Unix epoch, as reported by the file system.
    pub file_modified_at: i64,
    pub fingerprint: String,
    pub format: AudioFormat,
    pub duration_ms: u64,
    pub bitrate: Option<u32>,
    pub tag_title: Option<String>,
    pub tag_artist: Option<String>,
    pub tag_album: Option<String>,
    pub has_cover: bool,
    pub guessed_title: Option<String>,
    pub guessed_artist: Option<String>,
    pub override_title: Option<String>,
    pub override_artist: Option<String>,
    /// Unix seconds.
    pub first_seen_at: i64,
    /// Unix seconds; `None` while the file is present.
    pub missing_since: Option<i64>,
    /// Why the track last failed to play; cleared when it plays to the end.
    pub last_error: Option<String>,
    /// Plays that reached the completed ratio, counted from `plays`.
    pub play_count: u32,
    /// Whether any play is stored, completed or not (the "New" rule, R94).
    pub has_play: bool,
    /// Unix seconds; `None` while the track is not liked.
    pub liked_at: Option<i64>,
}

impl TrackRow {
    pub fn stamp(&self) -> FileStamp {
        FileStamp {
            size: self.size,
            modified_at: self.file_modified_at,
        }
    }

    /// The file's own name, the last part of `rel_path`.
    pub fn file_name(&self) -> &str {
        self.rel_path.rsplit('/').next().unwrap_or(&self.rel_path)
    }

    /// Placeholder path for a missing track that gives its path up (paths are unique).
    pub fn released_path(&self) -> String {
        format!("{}\u{1}missing-{}", self.rel_path, self.id.0)
    }

    /// Column list and join that [`TrackRow::from_row`] expects, in this order.
    pub const SELECT: &'static str = "SELECT t.id, t.rel_path, t.size, t.file_modified_at, \
        t.fingerprint, t.format, t.duration_ms, t.bitrate, t.tag_title, t.tag_artist, \
        t.tag_album, t.has_cover, t.guessed_title, t.guessed_artist, o.title, o.artist, \
        t.first_seen_at, t.missing_since, t.last_error, \
        (SELECT COUNT(*) FROM plays p WHERE p.track_id = t.id AND p.completed = 1), \
        EXISTS (SELECT 1 FROM plays p WHERE p.track_id = t.id), \
        l.liked_at \
        FROM tracks t LEFT JOIN overrides o ON o.track_id = t.id \
        LEFT JOIN likes l ON l.track_id = t.id";

    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        let format_name: String = row.get(5)?;
        let format = AudioFormat::from_db_str(&format_name).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                5,
                rusqlite::types::Type::Text,
                format!("unknown audio format {format_name:?}").into(),
            )
        })?;
        Ok(Self {
            id: TrackId(row.get(0)?),
            rel_path: row.get(1)?,
            size: row.get::<_, i64>(2)? as u64,
            file_modified_at: row.get(3)?,
            fingerprint: row.get(4)?,
            format,
            duration_ms: row.get::<_, i64>(6)? as u64,
            bitrate: row.get(7)?,
            tag_title: row.get(8)?,
            tag_artist: row.get(9)?,
            tag_album: row.get(10)?,
            has_cover: row.get(11)?,
            guessed_title: row.get(12)?,
            guessed_artist: row.get(13)?,
            override_title: row.get(14)?,
            override_artist: row.get(15)?,
            first_seen_at: row.get(16)?,
            missing_since: row.get(17)?,
            last_error: row.get(18)?,
            play_count: row.get(19)?,
            has_play: row.get(20)?,
            liked_at: row.get(21)?,
        })
    }
}
