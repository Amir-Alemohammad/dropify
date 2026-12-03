use std::sync::Arc;

use tracing::warn;

use super::{Clock, TrackMapper, TrackRepository};
use crate::db::Database;
use crate::errors::AppError;
use crate::metadata::CoverCache;
use crate::types::Track;

/// Present tracks as the UI sees them. "New" means first seen after the last scan of the
/// previous session, which is fixed when the catalog is created.
pub struct TrackCatalog {
    repo: TrackRepository,
    covers: Arc<CoverCache>,
    clock: Arc<dyn Clock>,
    previous_scan_at: Option<i64>,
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
            clock,
            previous_scan_at,
        }
    }

    /// Every present track, ordered by id.
    pub fn all(&self) -> Result<Vec<Track>, AppError> {
        let now = self.clock.now();
        Ok(self
            .repo
            .list_present()?
            .iter()
            .map(|row| TrackMapper::to_track(row, now, self.previous_scan_at, &self.covers))
            .collect())
    }
}
