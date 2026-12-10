use std::path::Path;
use std::sync::Arc;

use tracing::warn;

use super::{
    Clock, FolderStatusReader, KnownArtistsSync, LibraryDeps, LibraryScanner, NewTrackIds,
    ProgressThrottle, ScanOptions, TickClock, TrackCatalog, TrackMetadataSource,
};
use crate::constants::events::{
    FOLDER_STATUS, LIBRARY_CHANGED, LIBRARY_SCAN_FINISHED, LIBRARY_SCAN_PROGRESS,
};
use crate::constants::limits::SCAN_PROGRESS_MAX_PER_SEC;
use crate::db::Database;
use crate::errors::AppError;
use crate::events::EventEmitter;
use crate::metadata::CoverCache;
use crate::types::{LibraryChanged, ScanLimits, ScanProgress, ScanReport, TrackId};
use crate::watcher::PendingDownloads;

/// Runs one scan and tells the UI about it: throttled progress, the finished report, what
/// changed, and the folder status. Keeps `KnownArtists` in step with the library.
pub struct ScanRunner {
    db: Arc<Database>,
    metadata: Arc<dyn TrackMetadataSource>,
    covers: Arc<CoverCache>,
    known_artists: KnownArtistsSync,
    limits: ScanLimits,
    clock: Arc<dyn Clock>,
    tick_clock: Arc<dyn TickClock>,
    catalog: Arc<TrackCatalog>,
    status: Arc<FolderStatusReader>,
    events: EventEmitter,
    pending: PendingDownloads,
}

impl ScanRunner {
    pub fn new(
        deps: &LibraryDeps,
        catalog: Arc<TrackCatalog>,
        status: Arc<FolderStatusReader>,
    ) -> Self {
        Self {
            db: deps.db.clone(),
            metadata: deps.metadata.clone(),
            covers: deps.covers.clone(),
            known_artists: KnownArtistsSync::new(deps.db.clone(), deps.known_artists.clone()),
            limits: deps.limits,
            clock: deps.clock.clone(),
            tick_clock: deps.tick_clock.clone(),
            catalog,
            status,
            events: deps.events.clone(),
            pending: deps.pending.clone(),
        }
    }

    /// Scans `root`, then publishes the outcome. Guesses re-derived by a known-artist refresh
    /// count as changes, since `before` is taken first. The folder status goes out even on
    /// failure.
    pub fn run(&self, root: &Path, options: ScanOptions) -> Result<ScanReport, AppError> {
        self.run_collecting(root, options).map(|(report, _)| report)
    }

    /// Like [`Self::run`], and also returns the ids of the tracks this scan added (R93).
    pub fn run_collecting(
        &self,
        root: &Path,
        options: ScanOptions,
    ) -> Result<(ScanReport, Vec<TrackId>), AppError> {
        let result = self.scan_and_publish(root, options);
        self.publish_status();
        result
    }

    fn scan_and_publish(
        &self,
        root: &Path,
        options: ScanOptions,
    ) -> Result<(ScanReport, Vec<TrackId>), AppError> {
        let started_at = self.clock.now();
        let before = self.catalog.all()?;
        self.known_artists.refresh();
        let report = self.scan(root, options)?;
        self.catalog.adopt_latest_scan_as_baseline();
        self.known_artists.refresh();
        self.events.emit(LIBRARY_SCAN_FINISHED, &report);
        let after = self.catalog.all()?;
        let changes = LibraryChanged::between(&before, &after);
        if !changes.is_empty() {
            self.events.emit(LIBRARY_CHANGED, &changes);
        }
        Ok((report, NewTrackIds::between(&before, &after, started_at)))
    }

    fn scan(&self, root: &Path, options: ScanOptions) -> Result<ScanReport, AppError> {
        let throttle = ProgressThrottle::new(SCAN_PROGRESS_MAX_PER_SEC, self.tick_clock.clone());
        LibraryScanner::new(self.db.clone(), self.metadata.clone(), self.limits)
            .with_clock(self.clock.clone())
            .with_options(options)
            .with_cover_cache(self.covers.clone())
            .with_pending(self.pending.clone())
            .scan(root, |read, seen| {
                if throttle.should_send(read == seen) {
                    self.events
                        .emit(LIBRARY_SCAN_PROGRESS, &ScanProgress { seen, read });
                }
            })
    }

    fn publish_status(&self) {
        match self.status.read() {
            Ok(status) => self.events.emit(FOLDER_STATUS, &status),
            Err(error) => warn!(%error, "cannot read the folder status"),
        }
    }
}
