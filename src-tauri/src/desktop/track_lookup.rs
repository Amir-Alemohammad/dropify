use crate::library::TrackCatalog;
use crate::types::{Track, TrackId};

/// Finds a library track by id, as the library shows it.
pub trait TrackLookup: Send + Sync {
    fn find(&self, id: TrackId) -> Option<Track>;
}

impl TrackLookup for TrackCatalog {
    fn find(&self, id: TrackId) -> Option<Track> {
        self.track(id).ok()
    }
}
