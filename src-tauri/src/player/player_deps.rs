use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::AudioOutput;
use crate::db::Database;
use crate::events::EventEmitter;
use crate::library::{Clock, SystemClock, TrackCatalog};
use crate::settings::SettingsStore;

/// Everything a `PlayerService` is built from. Fields are public so tests can swap the clock
/// and the random source.
pub struct PlayerDeps {
    pub db: Arc<Database>,
    pub settings: Arc<SettingsStore>,
    pub events: EventEmitter,
    /// The library's view of tracks, shared so tracks the player changes are announced
    /// exactly as the library maps them.
    pub catalog: Arc<TrackCatalog>,
    pub output: Box<dyn AudioOutput>,
    pub clock: Arc<dyn Clock>,
    /// Shuffles the queue.
    pub rng: Box<dyn Rng + Send>,
}

impl PlayerDeps {
    /// The real clock and a random source seeded from the time.
    pub fn new(
        db: Arc<Database>,
        settings: Arc<SettingsStore>,
        events: EventEmitter,
        catalog: Arc<TrackCatalog>,
        output: Box<dyn AudioOutput>,
    ) -> Self {
        Self {
            db,
            settings,
            events,
            catalog,
            output,
            clock: Arc::new(SystemClock),
            rng: Box::new(StdRng::seed_from_u64(Self::time_seed())),
        }
    }

    fn time_seed() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos() as u64)
    }
}
