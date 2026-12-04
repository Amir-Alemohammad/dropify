use std::sync::Arc;

use super::{KnownArtistsSync, OverrideRepository, TrackCatalog};
use crate::constants::events::LIBRARY_CHANGED;
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::types::{LibraryChanged, TagEdit, Track, TrackId};

/// Saves and resets the user's title and artist for a track, then tells the UI.
///
/// Overrides live in the `overrides` table, which scans never write, so edits do not need
/// the scan gate: a scan running at the same time keeps the override and reads it back.
pub struct TrackEditor {
    overrides: OverrideRepository,
    catalog: Arc<TrackCatalog>,
    known_artists: KnownArtistsSync,
    events: EventEmitter,
}

impl TrackEditor {
    pub fn new(
        overrides: OverrideRepository,
        catalog: Arc<TrackCatalog>,
        known_artists: KnownArtistsSync,
        events: EventEmitter,
    ) -> Self {
        Self {
            overrides,
            catalog,
            known_artists,
            events,
        }
    }

    /// Stores the edit as the track's override. A blank field has no override.
    pub fn save(&self, edit: &TagEdit) -> Result<Track, AppError> {
        self.catalog.ensure_present(edit.track_id)?;
        self.overrides.upsert(
            edit.track_id,
            Self::filled(&edit.title),
            Self::filled(&edit.artist),
        )?;
        // The optional write of the values into the file goes here (`edit.write_to_file`).
        self.publish(edit.track_id)
    }

    /// Drops the track's override, back to its tag or guessed values.
    pub fn reset(&self, id: TrackId) -> Result<Track, AppError> {
        self.catalog.ensure_present(id)?;
        self.overrides.delete(id)?;
        self.publish(id)
    }

    /// Refreshes the known artists, sends the changed track and returns it.
    fn publish(&self, id: TrackId) -> Result<Track, AppError> {
        self.known_artists.refresh();
        let track = self.catalog.track(id)?;
        self.events
            .emit(LIBRARY_CHANGED, &LibraryChanged::all(vec![track.clone()]));
        Ok(track)
    }

    fn filled(value: &Option<String>) -> Option<&str> {
        value.as_deref().map(str::trim).filter(|v| !v.is_empty())
    }
}
