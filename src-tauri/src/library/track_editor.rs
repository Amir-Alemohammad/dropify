use std::sync::Arc;

use tracing::warn;

use super::{KnownArtistsSync, OverrideRepository, ScanGate, TrackCatalog, TrackFileWriter};
use crate::constants::events::LIBRARY_CHANGED;
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::types::{LibraryChanged, TagEdit, Track, TrackId};

/// Saves and resets the user's title and artist for a track, then tells the UI.
///
/// Every save and reset runs alone on the scan gate. A scan running at the same time would
/// otherwise publish its pre-edit values after the edit, and a file write would change the
/// file under the scan.
pub struct TrackEditor {
    overrides: OverrideRepository,
    catalog: Arc<TrackCatalog>,
    known_artists: KnownArtistsSync,
    events: EventEmitter,
    gate: Arc<ScanGate>,
    file_writer: TrackFileWriter,
}

impl TrackEditor {
    pub fn new(
        overrides: OverrideRepository,
        catalog: Arc<TrackCatalog>,
        known_artists: KnownArtistsSync,
        events: EventEmitter,
        gate: Arc<ScanGate>,
        file_writer: TrackFileWriter,
    ) -> Self {
        Self {
            overrides,
            catalog,
            known_artists,
            events,
            gate,
            file_writer,
        }
    }

    /// Stores the edit as the track's override. A blank field has no override. With
    /// `write_to_file` the values also go into the audio file; when that fails the override
    /// stays, the UI is still told, and the write error is returned.
    pub fn save(&self, edit: &TagEdit) -> Result<Track, AppError> {
        self.gate.run_exclusive(|| {
            self.catalog.ensure_present(edit.track_id)?;
            let (title, artist) = (Self::filled(&edit.title), Self::filled(&edit.artist));
            self.overrides.upsert(edit.track_id, title, artist)?;
            let written = self.write_if_asked(edit);
            if let Err(error) = &written {
                // The reason only; never the file's contents or the typed values.
                warn!(track_id = edit.track_id.0, %error, "writing the tags into the file failed");
            }
            let track = self.publish(edit.track_id)?;
            written.map(|()| track)
        })
    }

    /// Drops the track's override, back to its tag or guessed values.
    pub fn reset(&self, id: TrackId) -> Result<Track, AppError> {
        self.gate.run_exclusive(|| {
            self.catalog.ensure_present(id)?;
            self.overrides.delete(id)?;
            self.publish(id)
        })
    }

    /// The file gets the displayed values, not the overrides: a guessed field the user left
    /// alone is written too, while it never becomes an override.
    fn write_if_asked(&self, edit: &TagEdit) -> Result<(), AppError> {
        if !edit.write_to_file {
            return Ok(());
        }
        let (title, artist) = (
            Self::filled(&edit.file_title),
            Self::filled(&edit.file_artist),
        );
        self.file_writer.write(edit.track_id, title, artist)
    }

    /// Refreshes the known artists, sends the changed track (plus any track whose guessed
    /// name the refresh changed) and returns it.
    fn publish(&self, id: TrackId) -> Result<Track, AppError> {
        let reguessed = self.known_artists.refresh();
        let track = self.catalog.track(id)?;
        let mut changed = vec![track.clone()];
        changed.extend(
            reguessed
                .into_iter()
                .filter(|other| *other != id)
                .filter_map(|other| self.catalog.track(other).ok()),
        );
        self.events
            .emit(LIBRARY_CHANGED, &LibraryChanged::all(changed));
        Ok(track)
    }

    fn filled(value: &Option<String>) -> Option<&str> {
        value.as_deref().map(str::trim).filter(|v| !v.is_empty())
    }
}
