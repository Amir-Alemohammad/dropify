use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use tracing::warn;

use super::read_file::ReadFile;
use super::scan_tally::ScanTally;
use super::{
    Clock, Fingerprinter, FolderWalker, MissingPool, ScanOptions, SystemClock, TrackMetadataSource,
    TrackRepository, TrackRow, TrackWrite, WriteBatch,
};
use crate::constants::limits::MISSING_RETENTION_DAYS;
use crate::constants::timing::SECONDS_PER_DAY;
use crate::db::Database;
use crate::errors::AppError;
use crate::metadata::CoverCache;
use crate::types::{FileEntry, FileStamp, ScanLimits, ScanReport, TrackId};
use crate::watcher::PendingDownloads;

/// Brings the library table in line with the watched folder. Only reads the folder (P2);
/// audio is read outside any database lock, and writes are committed in batches.
pub struct LibraryScanner {
    repo: TrackRepository,
    metadata: Arc<dyn TrackMetadataSource>,
    limits: ScanLimits,
    clock: Arc<dyn Clock>,
    options: ScanOptions,
    covers: Option<Arc<CoverCache>>,
    pending: PendingDownloads,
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
            options: ScanOptions::default(),
            covers: None,
            pending: PendingDownloads::new(),
        }
    }

    pub fn with_options(mut self, options: ScanOptions) -> Self {
        self.options = options;
        self
    }

    /// Caches embedded covers while scanning.
    pub fn with_cover_cache(mut self, covers: Arc<CoverCache>) -> Self {
        self.covers = Some(covers);
        self
    }

    /// Leaves out files the folder watcher still holds back: they are neither added nor
    /// updated, and a track already at such a path is not marked missing.
    pub fn with_pending(mut self, pending: PendingDownloads) -> Self {
        self.pending = pending;
        self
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
        let mut tally = ScanTally::new(self.mark_vanished(&entries, &known, started_at)?);
        let entries = self.without_pending(entries);
        let mut pool = MissingPool::new(self.repo.list_missing()?);
        let mut batch = WriteBatch::new(&self.repo, started_at);
        let total = entries.len() as u32;
        for (index, entry) in entries.iter().enumerate() {
            let present = known.remove(&entry.rel_path);
            if let Some(writes) = self.handle(entry, present, &mut pool, &mut tally) {
                batch.push(writes);
            }
            batch.flush_if_full(index + 1)?;
            on_progress(index as u32 + 1, total);
        }
        batch.flush()?;
        self.repo
            .purge_missing_older_than(started_at - MISSING_RETENTION_DAYS * SECONDS_PER_DAY)?;
        let report = tally.into_report(self.repo.count_present()?, self.clock.now());
        self.repo.record_scan(started_at, &report)?;
        Ok(report)
    }

    /// Drops the files the watcher still holds. Called after `mark_vanished`, which counts
    /// them as walked, so their tracks stay as they are this round.
    fn without_pending(&self, entries: Vec<FileEntry>) -> Vec<FileEntry> {
        entries
            .into_iter()
            .filter(|entry| !self.pending.contains(&entry.abs_path))
            .collect()
    }

    fn index_present(&self) -> Result<HashMap<String, TrackRow>, AppError> {
        Ok(self
            .repo
            .list_present()?
            .into_iter()
            .map(|row| (row.rel_path.clone(), row))
            .collect())
    }

    /// Marks present tracks whose file is gone; returns their ids.
    fn mark_vanished(
        &self,
        entries: &[FileEntry],
        known: &HashMap<String, TrackRow>,
        now: i64,
    ) -> Result<Vec<TrackId>, AppError> {
        let walked: HashSet<&str> = entries.iter().map(|e| e.rel_path.as_str()).collect();
        let vanished: Vec<TrackId> = known
            .values()
            .filter(|row| !walked.contains(row.rel_path.as_str()))
            .map(|row| row.id)
            .collect();
        self.repo.mark_missing(&vanished, now)?;
        Ok(vanished)
    }

    /// Decides what one file needs. `None` means it was skipped this round.
    fn handle(
        &self,
        entry: &FileEntry,
        present: Option<TrackRow>,
        pool: &mut MissingPool,
        tally: &mut ScanTally,
    ) -> Option<Vec<TrackWrite>> {
        match present {
            Some(row) if row.stamp() == entry.stamp() => {
                self.recache_missing_cover(&row, entry);
                Some(Vec::new())
            }
            Some(row) => {
                let read = self.read_stable(entry)?;
                if self.is_other_file(&row, &read) {
                    return self.replace_present(row, entry, read, tally);
                }
                tally.updated();
                Some(vec![Self::update(row.id, entry, read)])
            }
            None => self.handle_new_path(entry, pool, tally),
        }
    }

    /// With path reuse off, a changed file whose content is not the track's is another file.
    fn is_other_file(&self, row: &TrackRow, read: &ReadFile) -> bool {
        !self.options.allow_path_reuse && read.fingerprint != row.fingerprint
    }

    /// The present track at this path is gone (marked missing, path released) and the file
    /// there is a new track.
    fn replace_present(
        &self,
        row: TrackRow,
        entry: &FileEntry,
        read: ReadFile,
        tally: &mut ScanTally,
    ) -> Option<Vec<TrackWrite>> {
        self.repo
            .mark_missing(&[row.id], self.clock.now())
            .map_err(|error| warn!(path = %entry.rel_path, %error, "could not mark track missing"))
            .ok()?;
        tally.vanished(row.id);
        tally.added();
        Some(vec![
            TrackWrite::ReleasePath {
                id: row.id,
                new_path: row.released_path(),
            },
            TrackWrite::Insert {
                entry: entry.clone(),
                fingerprint: read.fingerprint,
                meta: read.meta,
            },
        ])
    }

    /// A path with no present track. In order: the same file back at its path, a moved or
    /// renamed file (same content), a changed file at a missing track's path, a new file.
    fn handle_new_path(
        &self,
        entry: &FileEntry,
        pool: &mut MissingPool,
        tally: &mut ScanTally,
    ) -> Option<Vec<TrackWrite>> {
        let read = self.read_stable(entry)?;
        if let Some(row) = pool.take_same_file(&entry.rel_path, &read.fingerprint) {
            tally.restored(row.id);
            return Some(vec![Self::restore(row.id, entry)]);
        }
        if let Some(row) = pool.take_by_fingerprint(&read.fingerprint) {
            tally.restored(row.id);
            let mut writes = Self::release(pool, &entry.rel_path);
            writes.push(Self::restore(row.id, entry));
            return Some(writes);
        }
        if self.options.allow_path_reuse {
            if let Some(row) = pool.take_by_path(&entry.rel_path) {
                tally.restored(row.id);
                return Some(vec![
                    Self::update(row.id, entry, read),
                    Self::restore(row.id, entry),
                ]);
            }
        }
        tally.added();
        let mut writes = Self::release(pool, &entry.rel_path);
        writes.push(TrackWrite::Insert {
            entry: entry.clone(),
            fingerprint: read.fingerprint,
            meta: read.meta,
        });
        Some(writes)
    }

    /// Frees the path for a file that takes it while a missing track still sits there.
    fn release(pool: &mut MissingPool, rel_path: &str) -> Vec<TrackWrite> {
        pool.release_path(rel_path)
            .map(|(id, new_path)| TrackWrite::ReleasePath { id, new_path })
            .into_iter()
            .collect()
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
        if FileStamp::of(&entry.abs_path) != Some(entry.stamp()) {
            warn!(path = %entry.rel_path, "file changed or vanished while scanning, skipped this round");
            return None;
        }
        self.cache_cover(entry, &read);
        Some(read)
    }

    /// Caches the cover outside any database lock. A failure never skips the track.
    fn cache_cover(&self, entry: &FileEntry, read: &ReadFile) {
        if let Some(covers) = self.covers.as_ref().filter(|_| read.meta.has_cover) {
            covers.ensure_or_warn(&read.fingerprint, &entry.abs_path);
        }
    }

    /// An unchanged track whose cached cover is gone (a cleared cache, or a fingerprint that
    /// a tag write changed) gets it back. Costs one stat when the cover is there.
    fn recache_missing_cover(&self, row: &TrackRow, entry: &FileEntry) {
        let Some(covers) = self.covers.as_ref().filter(|_| row.has_cover) else {
            return;
        };
        if covers.existing(&row.fingerprint).is_none() {
            covers.ensure_or_warn(&row.fingerprint, &entry.abs_path);
        }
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
