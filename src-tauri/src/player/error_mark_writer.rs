use std::sync::Arc;

use tracing::warn;

use crate::constants::events::LIBRARY_CHANGED;
use crate::events::EventEmitter;
use crate::library::{TrackCatalog, TrackRepository};
use crate::types::{LibraryChanged, Track, TrackId};

/// Stores or clears a track's play error and tells the UI at once, with `library:changed`
/// carrying the track as the library maps it (R65), so its error icon appears and clears
/// during the session.
pub(super) struct ErrorMarkWriter {
    tracks: TrackRepository,
    catalog: Arc<TrackCatalog>,
    events: EventEmitter,
}

impl ErrorMarkWriter {
    pub(super) fn new(
        tracks: TrackRepository,
        catalog: Arc<TrackCatalog>,
        events: EventEmitter,
    ) -> Self {
        Self {
            tracks,
            catalog,
            events,
        }
    }

    /// Writes every mark, then announces the tracks it changed in one event.
    pub(super) fn write(&self, marks: &[(TrackId, Option<String>)]) {
        let changed: Vec<Track> = marks
            .iter()
            .filter(|(id, reason)| self.store(*id, reason.as_deref()))
            .filter_map(|(id, _)| self.mapped(*id))
            .collect();
        if !changed.is_empty() {
            self.events.emit(
                LIBRARY_CHANGED,
                &LibraryChanged {
                    changed,
                    removed: Vec::new(),
                },
            );
        }
    }

    fn store(&self, id: TrackId, reason: Option<&str>) -> bool {
        self.tracks
            .set_last_error(id, reason)
            .inspect_err(|error| warn!(%error, track = id.0, "cannot store the track's play error"))
            .is_ok()
    }

    /// The track as the UI sees it; a track gone from the library is not announced.
    fn mapped(&self, id: TrackId) -> Option<Track> {
        self.catalog
            .track(id)
            .inspect_err(|error| warn!(%error, track = id.0, "cannot announce the track"))
            .ok()
    }
}
