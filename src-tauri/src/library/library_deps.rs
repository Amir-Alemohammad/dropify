use std::path::PathBuf;
use std::sync::Arc;

use super::{Clock, SystemClock, SystemTickClock, TickClock, TrackMetadataSource};
use crate::constants::tag_writing::TAG_BACKUP_DIR_NAME;
use crate::db::Database;
use crate::events::EventEmitter;
use crate::metadata::{CoverCache, KnownArtists, TagReader};
use crate::paths::AppPaths;
use crate::settings::SettingsStore;
use crate::types::ScanLimits;
use crate::watcher::{PendingDownloads, WatchHealth};

/// Everything a `LibraryService` is built from. Fields are public so tests can swap the
/// metadata source, limits and clocks.
pub struct LibraryDeps {
    pub db: Arc<Database>,
    pub settings: Arc<SettingsStore>,
    pub events: EventEmitter,
    pub metadata: Arc<dyn TrackMetadataSource>,
    pub covers: Arc<CoverCache>,
    pub known_artists: Arc<KnownArtists>,
    pub limits: ScanLimits,
    pub clock: Arc<dyn Clock>,
    pub tick_clock: Arc<dyn TickClock>,
    /// Where copies of files are kept while their tags are written.
    pub backup_dir: PathBuf,
    /// Downloads the folder watcher still holds back; scans skip them.
    pub pending: PendingDownloads,
    /// What the folder watcher reports for the folder status.
    pub watch_health: WatchHealth,
}

impl LibraryDeps {
    /// Real clocks and default limits around the given pieces. The backup folder defaults to a
    /// system temp folder; the production wiring uses Dropify's cache directory.
    pub fn new(
        db: Arc<Database>,
        settings: Arc<SettingsStore>,
        events: EventEmitter,
        metadata: Arc<dyn TrackMetadataSource>,
        covers: Arc<CoverCache>,
        known_artists: Arc<KnownArtists>,
    ) -> Self {
        Self {
            db,
            settings,
            events,
            metadata,
            covers,
            known_artists,
            limits: ScanLimits::default(),
            clock: Arc::new(SystemClock),
            tick_clock: Arc::new(SystemTickClock::new()),
            backup_dir: std::env::temp_dir().join(TAG_BACKUP_DIR_NAME),
            pending: PendingDownloads::new(),
            watch_health: WatchHealth::new(),
        }
    }

    /// The production wiring: `TagReader` shares one `KnownArtists`; covers go to the cache dir.
    pub fn production(
        db: Arc<Database>,
        settings: Arc<SettingsStore>,
        events: EventEmitter,
        paths: &AppPaths,
    ) -> Self {
        let known_artists = Arc::new(KnownArtists::default());
        let metadata = Arc::new(TagReader::new(known_artists.clone()));
        let covers = Arc::new(CoverCache::new(paths.cache_dir()));
        let mut deps = Self::new(db, settings, events, metadata, covers, known_artists);
        deps.backup_dir = paths.tag_backup_dir();
        deps
    }
}
