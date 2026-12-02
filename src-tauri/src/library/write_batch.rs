use super::TrackRepository;
use crate::constants::limits::SCAN_BATCH_FILES;
use crate::errors::AppError;
use crate::types::TrackWrite;

/// Collects scan writes and commits them one transaction per `SCAN_BATCH_FILES` files.
pub struct WriteBatch<'a> {
    repo: &'a TrackRepository,
    now: i64,
    pending: Vec<TrackWrite>,
}

impl<'a> WriteBatch<'a> {
    pub fn new(repo: &'a TrackRepository, now: i64) -> Self {
        Self {
            repo,
            now,
            pending: Vec::new(),
        }
    }

    /// Queues the writes of one file (kept together in the same transaction).
    pub fn push(&mut self, writes: impl IntoIterator<Item = TrackWrite>) {
        self.pending.extend(writes);
    }

    /// Commits when a full batch of files has been queued.
    pub fn flush_if_full(&mut self, files_queued: usize) -> Result<(), AppError> {
        if files_queued.is_multiple_of(SCAN_BATCH_FILES) {
            self.flush()?;
        }
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), AppError> {
        if self.pending.is_empty() {
            return Ok(());
        }
        self.repo.apply(&self.pending, self.now)?;
        self.pending.clear();
        Ok(())
    }
}
