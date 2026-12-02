use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use walkdir::{DirEntry, WalkDir};

use super::ogg_probe::OggProbe;
use crate::errors::AppError;
use crate::types::{AudioFormat, FileEntry, ScanLimits};

/// A walked file plus what is needed to drop duplicates reached through symlinks.
struct Candidate {
    entry: FileEntry,
    canonical: PathBuf,
    is_alias: bool,
}

/// Lists the audio files under a watched folder. Read-only: never changes anything on disk.
pub struct FolderWalker {
    root: PathBuf,
    limits: ScanLimits,
}

impl FolderWalker {
    pub fn new(root: impl Into<PathBuf>, limits: ScanLimits) -> Self {
        Self {
            root: root.into(),
            limits,
        }
    }

    /// Files up to `max_depth` folder levels below the root, ordered by path.
    pub fn walk(&self) -> Result<Vec<FileEntry>, AppError> {
        let canonical_root = self
            .root
            .canonicalize()
            .map_err(|e| AppError::Folder(format!("{}: {e}", self.root.display())))?;
        let mut candidates = Vec::new();
        // A file in the Nth folder level sits at walkdir depth N + 1.
        let walker = WalkDir::new(&self.root)
            .follow_links(true)
            .max_depth(self.limits.max_depth + 1)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(|entry| !Self::is_hidden(entry));
        for item in walker {
            let Ok(dir_entry) = item else {
                continue; // unreadable entry or symlink loop: skip it
            };
            if !dir_entry.file_type().is_file() {
                continue;
            }
            if let Some(candidate) = self.to_candidate(&dir_entry, &canonical_root) {
                candidates.push(candidate);
            }
        }
        Ok(Self::dedupe(candidates))
    }

    /// One entry per real file: paths without symlinked components always win, and a symlink
    /// alias is kept only when its target is not otherwise reached (first alias wins).
    fn dedupe(candidates: Vec<Candidate>) -> Vec<FileEntry> {
        let real: HashSet<PathBuf> = candidates
            .iter()
            .filter(|c| !c.is_alias)
            .map(|c| c.canonical.clone())
            .collect();
        let mut aliased = HashSet::new();
        candidates
            .into_iter()
            .filter(|c| {
                !c.is_alias || (!real.contains(&c.canonical) && aliased.insert(c.canonical.clone()))
            })
            .map(|c| c.entry)
            .collect()
    }

    fn is_hidden(entry: &DirEntry) -> bool {
        entry.depth() > 0 && entry.file_name().to_string_lossy().starts_with('.')
    }

    fn to_candidate(&self, dir_entry: &DirEntry, canonical_root: &Path) -> Option<Candidate> {
        let path = dir_entry.path();
        let format = AudioFormat::from_extension(path.extension()?.to_str()?)?;
        let canonical = path.canonicalize().ok()?;
        if !canonical.starts_with(canonical_root) {
            return None;
        }
        let metadata = dir_entry.metadata().ok()?;
        if metadata.len() < self.limits.min_bytes {
            return None;
        }
        if format == AudioFormat::OggVorbis && OggProbe::is_opus(path) {
            return None;
        }
        let rel_path = self.rel_path(path)?;
        let is_alias = canonical != canonical_root.join(&rel_path);
        let entry = FileEntry {
            rel_path,
            abs_path: path.to_path_buf(),
            size: metadata.len(),
            modified_at: Self::modified_ms(&metadata),
            format,
        };
        Some(Candidate {
            entry,
            canonical,
            is_alias,
        })
    }

    fn rel_path(&self, path: &Path) -> Option<String> {
        let relative = path.strip_prefix(&self.root).ok()?;
        let parts: Vec<_> = relative.iter().map(|p| p.to_string_lossy()).collect();
        Some(parts.join("/"))
    }

    fn modified_ms(metadata: &std::fs::Metadata) -> i64 {
        metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as i64)
    }
}
