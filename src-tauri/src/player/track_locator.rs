use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::external_path_check::ExternalPathCheck;
use super::TrackDecoder;
use crate::errors::AppError;
use crate::library::{TrackMapper, TrackRepository, TrackRow};
use crate::settings::SettingsStore;
use crate::types::{LocatedTrack, TrackId};

/// Finds the file of a track to play. A library track is playable while its row is present
/// and its file is still in the watched folder (FR-005-13).
pub(super) struct TrackLocator {
    tracks: TrackRepository,
    settings: Arc<SettingsStore>,
}

impl TrackLocator {
    pub(super) fn new(tracks: TrackRepository, settings: Arc<SettingsStore>) -> Self {
        Self { tracks, settings }
    }

    /// The library track `id`, or `None` when it cannot be played because it or its file is
    /// gone.
    pub(super) fn locate(&self, id: TrackId) -> Result<Option<LocatedTrack>, AppError> {
        let Some(row) = self.tracks.get(id)? else {
            return Ok(None);
        };
        let path = PathBuf::from(self.settings.get().watched_folder).join(&row.rel_path);
        let present = row.missing_since.is_none() && path.is_file();
        Ok(present.then(|| Self::located(&row, path)))
    }

    /// A file outside the library: named after the file, never stored. Fails with
    /// `InvalidInput` when the path is not an absolute audio file, and when it cannot be opened
    /// as audio.
    pub(super) fn external(path: &Path) -> Result<LocatedTrack, AppError> {
        ExternalPathCheck::validate(path)?;
        let info = TrackDecoder::probe(path)?;
        let title = path
            .file_stem()
            .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
        Ok(LocatedTrack {
            id: None,
            path: path.to_path_buf(),
            title,
            duration_ms: info.duration_ms,
            had_error: false,
        })
    }

    fn located(row: &TrackRow, path: PathBuf) -> LocatedTrack {
        LocatedTrack {
            id: Some(row.id),
            path,
            title: TrackMapper::display_title(row),
            duration_ms: row.duration_ms,
            had_error: row.last_error.is_some(),
        }
    }
}
