use std::path::{Path, PathBuf};

use super::engine_track::EngineTrack;

/// The track to play after the current one: the path the player asked for and, once the
/// current track nears its end, the track queued on the stream behind it. The path is kept
/// until the hand-over, so a queued track dropped by a seek or a new device is queued again.
#[derive(Default)]
pub(super) struct NextTrack {
    path: Option<PathBuf>,
    queued: Option<EngineTrack>,
    /// Opening the path failed; it is not tried again until the stream is rebuilt.
    unopenable: bool,
}

impl NextTrack {
    /// Asks for `path` next. Returns true when a different track was already queued on the
    /// stream, which must then be rebuilt without it.
    pub(super) fn set(&mut self, path: Option<PathBuf>) -> bool {
        if path == self.path {
            return false;
        }
        self.path = path;
        self.unopenable = false;
        self.queued.take().is_some()
    }

    pub(super) fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// A path waits to be queued and has not failed to open.
    pub(super) fn is_due(&self) -> bool {
        self.path.is_some() && self.queued.is_none() && !self.unopenable
    }

    pub(super) fn is_queued(&self) -> bool {
        self.queued.is_some()
    }

    pub(super) fn queue(&mut self, track: EngineTrack) {
        self.queued = Some(track);
    }

    pub(super) fn mark_unopenable(&mut self) {
        self.unopenable = true;
    }

    /// The stream lost the queued track; the path stays to queue it again.
    pub(super) fn unqueue(&mut self) {
        self.queued = None;
        self.unopenable = false;
    }

    /// Hands over the queued track, which becomes the current one.
    pub(super) fn take_queued(&mut self) -> Option<EngineTrack> {
        let track = self.queued.take()?;
        self.path = None;
        Some(track)
    }

    /// Hands over the path when nothing was queued.
    pub(super) fn take_path(&mut self) -> Option<PathBuf> {
        self.unopenable = false;
        self.path.take()
    }

    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }
}
