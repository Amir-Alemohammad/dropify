use std::path::Path;
use std::sync::Arc;

use tracing::warn;

use super::{Clock, NewBaseline, TrackDetailsMapper, TrackMapper, TrackRepository, TrackRow};
use crate::db::Database;
use crate::errors::AppError;
use crate::metadata::CoverCache;
use crate::types::{Track, TrackDetails, TrackId};

/// Present tracks as the UI sees them. "New" means first seen after the last scan of the
/// previous session, which is fixed when the catalog is created, and until a play or a week
/// has passed. Without a previous session the first finished scan sets it (R103).
pub struct TrackCatalog {
    repo: TrackRepository,
    covers: Arc<CoverCache>,
    baseline: NewBaseline,
    clock: Arc<dyn Clock>,
}

impl TrackCatalog {
    pub fn new(db: Arc<Database>, covers: Arc<CoverCache>, clock: Arc<dyn Clock>) -> Self {
        let repo = TrackRepository::new(db);
        let previous_scan_at = repo.last_scan_at().unwrap_or_else(|error| {
            warn!(%error, "cannot read the last scan time");
            None
        });
        Self {
            repo,
            covers,
            baseline: NewBaseline::starting_at(previous_scan_at),
            clock,
        }
    }

    /// Call after a scan finishes: in a first-ever session, the start of that scan becomes the
    /// "New" baseline, so tracks it found stay not new and later ones are new.
    pub fn adopt_latest_scan_as_baseline(&self) {
        match self.repo.last_scan_started_at() {
            Ok(Some(started_at)) => self.baseline.set_if_unset(started_at),
            Ok(None) => {}
            Err(error) => warn!(%error, "cannot read the last scan start"),
        }
    }

    /// Every present track, ordered by id.
    pub fn all(&self) -> Result<Vec<Track>, AppError> {
        Ok(self
            .repo
            .list_present()?
            .iter()
            .map(|row| self.to_track(row))
            .collect())
    }

    /// One present track.
    pub fn track(&self, id: TrackId) -> Result<Track, AppError> {
        Ok(self.to_track(&self.present_row(id)?))
    }

    /// One present track with its file facts; `folder` is the watched folder.
    pub fn details(&self, id: TrackId, folder: &Path) -> Result<TrackDetails, AppError> {
        let row = self.present_row(id)?;
        let track = self.to_track(&row);
        Ok(TrackDetailsMapper::to_details(&row, track, folder))
    }

    /// Fails with `NotFound` for an unknown or missing track.
    pub fn ensure_present(&self, id: TrackId) -> Result<(), AppError> {
        self.present_row(id).map(drop)
    }

    fn present_row(&self, id: TrackId) -> Result<TrackRow, AppError> {
        self.repo
            .get(id)?
            .filter(|row| row.missing_since.is_none())
            .ok_or_else(|| AppError::NotFound(format!("track {}", id.0)))
    }

    fn to_track(&self, row: &TrackRow) -> Track {
        TrackMapper::to_track(row, self.baseline.get(), self.clock.now(), &self.covers)
    }
}
