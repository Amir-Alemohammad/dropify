use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use tracing::warn;

use super::{
    Clock, FileStamp, Fingerprinter, FolderWalker, MissingPool, SystemClock, TrackMetadataSource,
    TrackRepository, TrackRow, WriteBatch,
};
use crate::constants::limits::MISSING_RETENTION_DAYS;
use crate::db::Database;
use crate::errors::AppError;
use crate::types::{FileEntry, ScanLimits, ScanReport, TrackId, TrackMetadata, TrackWrite};

const SECONDS_PER_DAY: i64 = 86_400;

/// Brings the library table in line with the watched folder. Only reads the folder (P2);
/// audio is read outside any database lock, and writes are committed in batches.
pub struct LibraryScanner {
    repo: TrackRepository,
    metadata: Arc<dyn TrackMetadataSource>,
    limits: ScanLimits,
    clock: Arc<dyn Clock>,
}

/// A file prepared for writing: its fingerprint and tag values.
struct ReadFile {
    fingerprint: String,
    meta: TrackMetadata,
}

impl LibraryScanner {
    pub fn new(
        db: Arc<Database>,
        metadata: Arc<dyn TrackMetadataSource>,
        limits: ScanLimits,
    ) -> Self {
        Self {
            repo: TrackRepository::new(db),
            metadata,
            limits,
            clock: Arc::new(SystemClock),
        }
    }

    /// Replaces the real clock (tests).
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Scans `root`. `on_progress(done, total)` runs after each file is handled.
    pub fn scan(
        &self,
        root: &Path,
        on_progress: impl Fn(u32, u32),
    ) -> Result<ScanReport, AppError> {
        let started_at = self.clock.now();
        let entries = FolderWalker::new(root, self.limits).walk()?;
        let mut known = self.index_present()?;
        let mut report = ScanReport {
            missing: self.mark_vanished(&entries, &known, started_at)?,
            ..ScanReport::default()
        };
        let mut pool = MissingPool::new(self.repo.list_missing()?);
        let mut batch = WriteBatch::new(&self.repo, started_at);
        let total = entries.len() as u32;
        let mut skipped = 0;
        for (index, entry) in entries.iter().enumerate() {
            let writes = self.handle(entry, known.remove(&entry.rel_path), &mut pool, &mut report);
            match writes {
                Some(writes) => batch.push(writes),
                None => skipped += 1,
            }
            batch.flush_if_full(index + 1)?;
            on_progress(index as u32 + 1, total);
        }
        batch.flush()?;
        self.repo
            .purge_missing_older_than(started_at - MISSING_RETENTION_DAYS * SECONDS_PER_DAY)?;
        report.total = total - skipped;
        report.finished_at = self.clock.now();
        self.repo.record_scan(started_at, &report)?;
        Ok(report)
    }

    fn index_present(&self) -> Result<HashMap<String, TrackRow>, AppError> {
        Ok(self
            .repo
            .list_present()?
            .into_iter()
            .map(|row| (row.rel_path.clone(), row))
            .collect())
    }

    /// Marks present tracks whose file is gone; returns how many.
    fn mark_vanished(
        &self,
        entries: &[FileEntry],
        known: &HashMap<String, TrackRow>,
        now: i64,
    ) -> Result<u32, AppError> {
        let walked: HashSet<&str> = entries.iter().map(|e| e.rel_path.as_str()).collect();
        let vanished: Vec<TrackId> = known
            .values()
            .filter(|row| !walked.contains(row.rel_path.as_str()))
            .map(|row| row.id)
            .collect();
        self.repo.mark_missing(&vanished, now)?;
        Ok(vanished.len() as u32)
    }

    /// Decides what one file needs. `None` means it was skipped this round.
    fn handle(
        &self,
        entry: &FileEntry,
        present: Option<TrackRow>,
        pool: &mut MissingPool,
        report: &mut ScanReport,
    ) -> Option<Vec<TrackWrite>> {
        match present {
            Some(row) if Self::is_unchanged(&row, entry) => Some(Vec::new()),
            Some(row) => {
                let read = self.read_stable(entry)?;
                report.updated += 1;
                Some(vec![Self::update(row.id, entry, read)])
            }
            None => self.handle_new_path(entry, pool, report),
        }
    }

    /// A path with no present track: a returned file, a moved or renamed one, or a new one.
    fn handle_new_path(
        &self,
        entry: &FileEntry,
        pool: &mut MissingPool,
        report: &mut ScanReport,
    ) -> Option<Vec<TrackWrite>> {
        let read = self.read_stable(entry)?;
        if let Some(row) = pool.take_by_path(&entry.rel_path) {
            report.restored += 1;
            let mut writes = Vec::new();
            if row.fingerprint != read.fingerprint {
                // Same track, new content: refresh it as well as restoring it.
                writes.push(Self::update(row.id, entry, read));
            }
            writes.push(Self::restore(row.id, entry));
            return Some(writes);
        }
        if let Some(row) = pool.take_by_fingerprint(&read.fingerprint) {
            report.restored += 1;
            return Some(vec![Self::restore(row.id, entry)]);
        }
        report.added += 1;
        Some(vec![TrackWrite::Insert {
            entry: entry.clone(),
            fingerprint: read.fingerprint,
            meta: read.meta,
        }])
    }

    fn is_unchanged(row: &TrackRow, entry: &FileEntry) -> bool {
        row.size == entry.size && row.file_modified_at == entry.modified_at
    }

    /// Fingerprint and tags of a file, or `None` when it cannot be read or is still being
    /// written (its size or time moved since the walk); it is picked up on a later scan.
    fn read_stable(&self, entry: &FileEntry) -> Option<ReadFile> {
        let file_name = entry.rel_path.rsplit('/').next().unwrap_or(&entry.rel_path);
        let read = Fingerprinter::fingerprint(&entry.abs_path)
            .and_then(|fingerprint| {
                let meta = self.metadata.read(&entry.abs_path, file_name)?;
                Ok(ReadFile { fingerprint, meta })
            })
            .map_err(|error| warn!(path = %entry.rel_path, %error, "could not read file, skipped"))
            .ok()?;
        let after = FileStamp::of(&entry.abs_path)?;
        if after.size != entry.size || after.modified_at != entry.modified_at {
            warn!(path = %entry.rel_path, "file changed while scanning, skipped this round");
            return None;
        }
        Some(read)
    }

    fn update(id: TrackId, entry: &FileEntry, read: ReadFile) -> TrackWrite {
        TrackWrite::Update {
            id,
            entry: entry.clone(),
            fingerprint: read.fingerprint,
            meta: read.meta,
        }
    }

    fn restore(id: TrackId, entry: &FileEntry) -> TrackWrite {
        TrackWrite::Restore {
            id,
            entry: entry.clone(),
        }
    }
}
