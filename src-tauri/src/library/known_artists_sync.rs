use std::sync::Arc;

use tracing::warn;

use super::TrackRepository;
use crate::metadata::KnownArtists;

/// Keeps `KnownArtists` in step with the artists stored in the library.
pub struct KnownArtistsSync {
    repo: TrackRepository,
    known: Arc<KnownArtists>,
}

impl KnownArtistsSync {
    pub fn new(repo: TrackRepository, known: Arc<KnownArtists>) -> Self {
        Self { repo, known }
    }

    /// Reloads the names; a failure is logged and the old names stay.
    pub fn refresh(&self) {
        match self.repo.distinct_present_artists() {
            Ok(names) => self.known.replace(names),
            Err(error) => warn!(%error, "cannot refresh the known artists"),
        }
    }
}
