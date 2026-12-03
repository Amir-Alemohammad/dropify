use std::path::Path;
use std::sync::Arc;

use tracing::warn;

use super::{
    Clock, FolderStatusReader, LibraryDeps, LibraryScanner, ProgressThrottle, ScanOptions,
    TickClock, TrackCatalog, TrackMetadataSource, TrackRepository,
};
use crate::constants::events::{
    FOLDER_STATUS, LIBRARY_CHANGED, LIBRARY_SCAN_FINISHED, LIBRARY_SCAN_PROGRESS,
};
use crate::constants::limits::SCAN_PROGRESS_MAX_PER_SEC;
use crate::db::Database;
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::metadata::{CoverCache, KnownArtists};
use crate::types::{LibraryChanged, ScanLimits, ScanProgress, ScanReport};

/// Runs one scan and tells the UI about it: throttled progress, the finished report, what
/// changed, and the folder status. Keeps `KnownArtists` in step with the library.
pub struct ScanRunner {
    db: Arc<Database>,
    repo: TrackRepository,
    metadata: Arc<dyn TrackMetadataSource>,
    covers: Arc<CoverCache>,
    known_artists: Arc<KnownArtists>,
    limits: ScanLimits,
    clock: Arc<dyn Clock>,
    tick_clock: Arc<dyn TickClock>,
    catalog: Arc<TrackCatalog>,
    status: Arc<FolderStatusReader>,
    events: EventEmitter,
}

impl ScanRunner {
    pub fn new(
        deps: &LibraryDeps,
        catalog: Arc<TrackCatalog>,
        status: Arc<FolderStatusReader>,
    ) -> Self {
        Self {
            repo: TrackRepository::new(deps.db.clone()),
            db: deps.db.clone(),
            metadata: deps.metadata.clone(),
            covers: deps.covers.clone(),
            known_artists: deps.known_artists.clone(),
            limits: deps.limits,
            clock: deps.clock.clone(),
            tick_clock: deps.tick_clock.clone(),
            catalog,
            status,
            events: deps.events.clone(),
        }
    }

    /// Scans `root`, then publishes the outcome. The folder status goes out even on failure.
    pub fn run(&self, root: &Path, options: ScanOptions) -> Result<ScanReport, AppError> {
        let result = self.scan_and_publish(root, options);
        self.publish_status();
        result
    }

    fn scan_and_publish(&self, root: &Path, options: ScanOptions) -> Result<ScanReport, AppError> {
        self.refresh_known_artists();
        let before = self.catalog.all()?;
        let report = self.scan(root, options)?;
        self.refresh_known_artists();
        self.events.emit(LIBRARY_SCAN_FINISHED, &report);
        let changes = LibraryChanged::between(&before, &self.catalog.all()?);
        if !changes.is_empty() {
            self.events.emit(LIBRARY_CHANGED, &changes);
        }
        Ok(report)
    }

    fn scan(&self, root: &Path, options: ScanOptions) -> Result<ScanReport, AppError> {
        let throttle = ProgressThrottle::new(SCAN_PROGRESS_MAX_PER_SEC, self.tick_clock.clone());
        LibraryScanner::new(self.db.clone(), self.metadata.clone(), self.limits)
            .with_clock(self.clock.clone())
            .with_options(options)
            .with_cover_cache(self.covers.clone())
            .scan(root, |read, seen| {
                if throttle.should_send(read == seen) {
                    self.events
                        .emit(LIBRARY_SCAN_PROGRESS, &ScanProgress { seen, read });
                }
            })
    }

    fn refresh_known_artists(&self) {
        match self.repo.distinct_present_artists() {
            Ok(names) => self.known_artists.replace(names),
            Err(error) => warn!(%error, "cannot refresh the known artists"),
        }
    }

    fn publish_status(&self) {
        match self.status.read() {
            Ok(status) => self.events.emit(FOLDER_STATUS, &status),
            Err(error) => warn!(%error, "cannot read the folder status"),
        }
    }
}
