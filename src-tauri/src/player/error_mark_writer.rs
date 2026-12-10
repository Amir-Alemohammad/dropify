use tracing::warn;

use super::changed_tracks_publisher::ChangedTracksPublisher;
use crate::library::TrackRepository;
use crate::types::TrackId;

/// Stores or clears a track's play error and tells the UI at once, so its error icon appears
/// and clears during the session.
pub(super) struct ErrorMarkWriter {
    tracks: TrackRepository,
    publisher: ChangedTracksPublisher,
}

impl ErrorMarkWriter {
    pub(super) fn new(tracks: TrackRepository, publisher: ChangedTracksPublisher) -> Self {
        Self { tracks, publisher }
    }

    /// Writes every mark, then announces the tracks it changed in one event.
    pub(super) fn write(&self, marks: &[(TrackId, Option<String>)]) {
        let stored: Vec<TrackId> = marks
            .iter()
            .filter(|(id, reason)| self.store(*id, reason.as_deref()))
            .map(|(id, _)| *id)
            .collect();
        self.publisher.publish(&stored);
    }

    fn store(&self, id: TrackId, reason: Option<&str>) -> bool {
        self.tracks
            .set_last_error(id, reason)
            .inspect_err(|error| warn!(%error, track = id.0, "cannot store the track's play error"))
            .is_ok()
    }
}
