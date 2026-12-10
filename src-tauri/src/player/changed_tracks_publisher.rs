use std::sync::Arc;

use tracing::warn;

use crate::constants::events::LIBRARY_CHANGED;
use crate::events::EventEmitter;
use crate::library::TrackCatalog;
use crate::types::{LibraryChanged, Track, TrackId};

/// Tells the UI that tracks changed behind the library's back (a play error, a recorded
/// play): `library:changed` carrying each track as the library maps it (R65), so the error
/// icon, the play count and the "New" badge follow during the session.
#[derive(Clone)]
pub(super) struct ChangedTracksPublisher {
    catalog: Arc<TrackCatalog>,
    events: EventEmitter,
}

impl ChangedTracksPublisher {
    pub(super) fn new(catalog: Arc<TrackCatalog>, events: EventEmitter) -> Self {
        Self { catalog, events }
    }

    /// One event for all of `ids`; a track gone from the library is not announced.
    pub(super) fn publish(&self, ids: &[TrackId]) {
        let changed: Vec<Track> = ids.iter().filter_map(|id| self.mapped(*id)).collect();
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

    fn mapped(&self, id: TrackId) -> Option<Track> {
        self.catalog
            .track(id)
            .inspect_err(|error| warn!(%error, track = id.0, "cannot announce the track"))
            .ok()
    }
}
