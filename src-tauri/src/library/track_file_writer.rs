use std::path::{Path, PathBuf};
use std::sync::Arc;

use tracing::warn;

use super::{
    Clock, OverrideRepository, TrackFileCheck, TrackMetadataSource, TrackRepository, TrackRow,
};
use crate::errors::AppError;
use crate::library::Fingerprinter;
use crate::metadata::{CoverCache, TagWriter};
use crate::settings::SettingsStore;
use crate::types::{FileEntry, FileStamp, TrackId};

/// Writes an override into the track's audio file and brings the track's stored file facts
/// (and its cached cover) up to date, so the next scan does not see the file as changed.
pub struct TrackFileWriter {
    tag_writer: TagWriter,
    tracks: TrackRepository,
    overrides: OverrideRepository,
    metadata: Arc<dyn TrackMetadataSource>,
    covers: Arc<CoverCache>,
    settings: Arc<SettingsStore>,
    clock: Arc<dyn Clock>,
}

impl TrackFileWriter {
    pub fn new(
        tag_writer: TagWriter,
        tracks: TrackRepository,
        overrides: OverrideRepository,
        metadata: Arc<dyn TrackMetadataSource>,
        covers: Arc<CoverCache>,
        settings: Arc<SettingsStore>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            tag_writer,
            tracks,
            overrides,
            metadata,
            covers,
            settings,
            clock,
        }
    }

    /// Writes the given fields into the file, then marks the override as written. Nothing is
    /// written when both fields are `None`, or when the file on disk is not the track's file.
    pub fn write(
        &self,
        id: TrackId,
        title: Option<&str>,
        artist: Option<&str>,
    ) -> Result<(), AppError> {
        if title.is_none() && artist.is_none() {
            return Ok(());
        }
        let row = self.row(id)?;
        let abs_path = PathBuf::from(self.settings.get().watched_folder).join(&row.rel_path);
        TrackFileCheck::ensure_same_file(&row, &abs_path)?;
        self.tag_writer
            .write_title_artist(&abs_path, title, artist)?;
        self.overrides.mark_written(id, self.clock.now())?;
        if let Err(error) = self.refresh_file_facts(&row, abs_path) {
            warn!(track = id.0, %error, "cannot refresh the track after writing its tags");
        }
        Ok(())
    }

    fn row(&self, id: TrackId) -> Result<TrackRow, AppError> {
        self.tracks
            .get(id)?
            .ok_or_else(|| AppError::NotFound(format!("track {}", id.0)))
    }

    /// Stores the file's new size, time, fingerprint and tag values, and caches the cover
    /// under the new fingerprint (covers are keyed by it, and the write changed it).
    fn refresh_file_facts(&self, row: &TrackRow, abs_path: PathBuf) -> Result<(), AppError> {
        let stamp = FileStamp::of(&abs_path)
            .ok_or_else(|| AppError::NotFound(format!("file of track {}", row.id.0)))?;
        let meta = self.metadata.read(&abs_path, &Self::file_name(&abs_path))?;
        let fingerprint = Fingerprinter::fingerprint(&abs_path)?;
        let entry = FileEntry {
            rel_path: row.rel_path.clone(),
            abs_path,
            size: stamp.size,
            modified_at: stamp.modified_at,
            format: row.format,
        };
        self.tracks
            .update_file(row.id, &entry, &fingerprint, &meta)?;
        if meta.has_cover {
            self.covers.ensure_or_warn(&fingerprint, &entry.abs_path);
        }
        Ok(())
    }

    fn file_name(abs_path: &Path) -> String {
        abs_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
}
