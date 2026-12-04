use std::sync::Arc;

use tracing::warn;

use super::{GuessRefresher, TrackRepository};
use crate::db::Database;
use crate::metadata::KnownArtists;
use crate::types::TrackId;

/// Keeps `KnownArtists` in step with the artists stored in the library, and the stored
/// guessed names in step with `KnownArtists`.
pub struct KnownArtistsSync {
    repo: TrackRepository,
    known: Arc<KnownArtists>,
    guesses: GuessRefresher,
}

impl KnownArtistsSync {
    pub fn new(db: Arc<Database>, known: Arc<KnownArtists>) -> Self {
        Self {
            repo: TrackRepository::new(db.clone()),
            guesses: GuessRefresher::new(TrackRepository::new(db), known.clone()),
            known,
        }
    }

    /// Reloads the names; when they changed, re-guesses the names that depend on them.
    /// Returns the tracks whose guess changed. A failure is logged and the old state stays.
    pub fn refresh(&self) -> Vec<TrackId> {
        let names = match self.repo.distinct_present_artists() {
            Ok(names) => names,
            Err(error) => {
                warn!(%error, "cannot refresh the known artists");
                return Vec::new();
            }
        };
        if self.known.replace(names) {
            self.refresh_guesses()
        } else {
            Vec::new()
        }
    }

    fn refresh_guesses(&self) -> Vec<TrackId> {
        self.guesses.refresh().unwrap_or_else(|error| {
            warn!(%error, "cannot refresh the guessed names");
            Vec::new()
        })
    }
}
