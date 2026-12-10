use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tracing::info;

use super::candidate::Candidate;
use super::{DecodeProbe, PendingDownloads};
use crate::constants::formats::IGNORED_TEMP_PATTERNS;
use crate::constants::limits::MIN_AUDIO_BYTES;
use crate::constants::timing::{
    SETTLE_GIVE_UP_AFTER, SETTLE_POLLED_UNDECODABLE_AFTER, SETTLE_STABLE_FOR,
};
use crate::library::TickClock;
use crate::types::{AudioFormat, FileActivity, SettleOutcome};

/// Holds new files back until they are complete (FR-004-2, R91, R104): the size has not changed
/// for [`SETTLE_STABLE_FOR`] and no writer has the file open. A file the OS reported then
/// settles even if it does not decode (it is listed as the start-up scan lists it, and playback
/// reports the error). A file found by polling has no close to wait for, so it settles when it
/// decodes, or once its size has not changed for [`SETTLE_POLLED_UNDECODABLE_AFTER`]. A
/// download with no activity for [`SETTLE_GIVE_UP_AFTER`] is given up on: it stops being probed
/// but stays in `pending` (so no scan lists it) until a new event for it or its removal.
pub struct DownloadSettler {
    clock: Arc<dyn TickClock>,
    probe: Arc<dyn DecodeProbe>,
    candidates: HashMap<PathBuf, Candidate>,
    pending: PendingDownloads,
    stable_for_ms: u64,
    give_up_after_ms: u64,
    polled_undecodable_after_ms: u64,
    min_bytes: u64,
}

impl DownloadSettler {
    pub fn new(clock: Arc<dyn TickClock>, probe: Arc<dyn DecodeProbe>) -> Self {
        Self {
            clock,
            probe,
            candidates: HashMap::new(),
            pending: PendingDownloads::new(),
            stable_for_ms: SETTLE_STABLE_FOR.as_millis() as u64,
            give_up_after_ms: SETTLE_GIVE_UP_AFTER.as_millis() as u64,
            polled_undecodable_after_ms: SETTLE_POLLED_UNDECODABLE_AFTER.as_millis() as u64,
            min_bytes: MIN_AUDIO_BYTES,
        }
    }

    /// Fills `pending` instead of a set of its own, so a scanner built earlier shares it.
    pub fn with_pending(mut self, pending: PendingDownloads) -> Self {
        self.pending = pending;
        self
    }

    /// Replaces the stability window and the give-up time (tests).
    pub fn with_windows(mut self, stable_for: Duration, give_up_after: Duration) -> Self {
        self.stable_for_ms = stable_for.as_millis() as u64;
        self.give_up_after_ms = give_up_after.as_millis() as u64;
        self
    }

    /// Replaces the smallest size that counts as audio.
    pub fn with_min_bytes(mut self, min_bytes: u64) -> Self {
        self.min_bytes = min_bytes;
        self
    }

    /// The shared set of paths still held; the scanner reads it.
    pub fn pending(&self) -> PendingDownloads {
        self.pending.clone()
    }

    /// Registers or refreshes a path the OS reported.
    pub fn observe(&mut self, path: &Path, activity: FileActivity) -> SettleOutcome {
        if Self::is_ignored(path) {
            return SettleOutcome::Ignored;
        }
        let now = self.clock.now_ms();
        let candidate = self.track(path, now, false);
        candidate.polled = false;
        match activity {
            FileActivity::Written => {
                candidate.open_for_write = true;
                candidate.last_activity = now;
            }
            FileActivity::Closed => candidate.open_for_write = false,
        }
        SettleOutcome::Pending
    }

    /// Registers a path found by polling; it has no events, so it never needs a close.
    pub fn observe_polled(&mut self, path: &Path) -> SettleOutcome {
        if Self::is_ignored(path) {
            return SettleOutcome::Ignored;
        }
        let now = self.clock.now_ms();
        self.track(path, now, true);
        SettleOutcome::Pending
    }

    pub fn forget(&mut self, path: &Path) {
        self.candidates.remove(path);
        self.pending.remove(path);
    }

    /// Re-checks every candidate and returns the ones that reached an end state.
    pub fn poll(&mut self) -> Vec<SettleOutcome> {
        let now = self.clock.now_ms();
        let paths: Vec<PathBuf> = self.candidates.keys().cloned().collect();
        let mut outcomes = Vec::new();
        for path in paths {
            match self.check(&path, now) {
                Some(SettleOutcome::Pending) => {}
                Some(outcome @ SettleOutcome::GaveUp(_)) => {
                    // Held for good (R98): no longer probed, still skipped by every scan until
                    // a new event for it arrives or it is removed.
                    self.candidates.remove(&path);
                    outcomes.push(outcome);
                }
                Some(outcome) => {
                    self.forget(&path);
                    outcomes.push(outcome);
                }
                None => self.forget(&path),
            }
        }
        outcomes
    }

    fn track(&mut self, path: &Path, now: u64, polled: bool) -> &mut Candidate {
        self.pending.insert(path);
        let size = fs::metadata(path).ok().map(|m| m.len());
        self.candidates
            .entry(path.to_path_buf())
            .or_insert_with(|| Candidate::new(now, polled, size))
    }

    /// One candidate's verdict: `Pending` keeps it, another outcome ends it, `None` means the
    /// file vanished.
    fn check(&mut self, path: &Path, now: u64) -> Option<SettleOutcome> {
        let size = fs::metadata(path).ok()?.len();
        let candidate = self.candidates.get_mut(path)?;
        if candidate.last_size != Some(size) {
            candidate.last_size = Some(size);
            candidate.last_activity = now;
        }
        let idle = now.saturating_sub(candidate.last_activity);
        let stable = idle >= self.stable_for_ms;
        let closed = candidate.polled || !candidate.open_for_write;
        if stable && closed {
            if size < self.min_bytes {
                return Some(SettleOutcome::Ignored);
            }
            if self.settles(path, idle) {
                return Some(SettleOutcome::Settled(path.to_path_buf()));
            }
        }
        if idle >= self.give_up_after_ms {
            return Some(SettleOutcome::GaveUp(path.to_path_buf()));
        }
        Some(SettleOutcome::Pending)
    }

    /// Whether a stable, closed candidate of full size settles now (R104).
    fn settles(&mut self, path: &Path, idle: u64) -> bool {
        if self.decodes(path) {
            return true;
        }
        let polled = self.candidates.get(path).is_some_and(|c| c.polled);
        if polled && idle < self.polled_undecodable_after_ms {
            return false;
        }
        info!(path = %path.display(), "download settled but does not decode; listed anyway");
        true
    }

    /// Runs the decode probe, at most once per change of the file: a failed probe is not
    /// repeated until new activity.
    fn decodes(&mut self, path: &Path) -> bool {
        let Some(candidate) = self.candidates.get_mut(path) else {
            return false;
        };
        if candidate.failed_probe_at == Some(candidate.last_activity) {
            return false;
        }
        if self.probe.is_playable(path) {
            return true;
        }
        candidate.failed_probe_at = Some(candidate.last_activity);
        false
    }

    /// Hidden means the file name starts with a dot. FolderWalker also skips hidden folders below
    /// the watched root, but the settler knows no root; such a path is released, and the rescan
    /// it triggers does not walk it.
    fn is_ignored(path: &Path) -> bool {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            return true;
        };
        name.starts_with('.')
            || !Self::is_audio(path)
            || IGNORED_TEMP_PATTERNS.iter().any(|p| name.contains(p))
    }

    fn is_audio(path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .and_then(AudioFormat::from_extension)
            .is_some()
    }
}
