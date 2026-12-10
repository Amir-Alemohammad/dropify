use std::path::Path;
use std::time::{Duration, Instant};

use super::folder_snapshot::FolderSnapshot;
use crate::errors::AppError;
use crate::types::{ScanLimits, SnapshotChanges};

/// The polling fallback: every `interval` it compares the folder with how it looked last time.
pub struct FolderPoller {
    previous: FolderSnapshot,
    interval: Duration,
    next_at: Instant,
}

impl FolderPoller {
    pub fn start(root: &Path, limits: ScanLimits, interval: Duration) -> Result<Self, AppError> {
        Ok(Self {
            previous: FolderSnapshot::take(root, limits)?,
            interval,
            next_at: Instant::now() + interval,
        })
    }

    /// How the folder looked at the last poll.
    pub fn snapshot(&self) -> &FolderSnapshot {
        &self.previous
    }

    /// The changes since the last poll, or `None` when no poll is due yet.
    pub fn poll_if_due(
        &mut self,
        root: &Path,
        limits: ScanLimits,
    ) -> Result<Option<SnapshotChanges>, AppError> {
        if Instant::now() < self.next_at {
            return Ok(None);
        }
        self.next_at = Instant::now() + self.interval;
        let current = FolderSnapshot::take(root, limits)?;
        let changes = current.changes_since(&self.previous);
        self.previous = current;
        Ok(Some(changes))
    }
}
