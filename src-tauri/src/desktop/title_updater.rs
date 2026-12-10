use std::sync::{Arc, Mutex};

use tracing::warn;

use super::{TitleTarget, TrackLookup, WindowTitle};
use crate::types::{LibraryChanged, PlayerState};

/// Turns a player state into the window title and shows it. It remembers the last state, so
/// a tag edit of the playing track can refresh the title without a new player event.
pub struct TitleUpdater {
    tracks: Arc<dyn TrackLookup>,
    target: Arc<dyn TitleTarget>,
    last: Mutex<Option<PlayerState>>,
}

impl TitleUpdater {
    pub fn new(tracks: Arc<dyn TrackLookup>, target: Arc<dyn TitleTarget>) -> Self {
        Self {
            tracks,
            target,
            last: Mutex::new(None),
        }
    }

    pub fn apply(&self, state: &PlayerState) {
        *self.last.lock().unwrap_or_else(|p| p.into_inner()) = Some(state.clone());
        self.show(state);
    }

    /// Shows the title of the last state again; nothing before the first state.
    pub fn refresh(&self) {
        if let Some(state) = self.last_state() {
            self.show(&state);
        }
    }

    /// Shows the title again when the change touches the track that is loaded.
    pub fn library_changed(&self, change: &LibraryChanged) {
        let Some(state) = self.last_state() else {
            return;
        };
        let Some(current) = state.current else {
            return;
        };
        let touched = change.changed.iter().any(|track| track.id == current)
            || change.removed.contains(&current);
        if touched {
            self.show(&state);
        }
    }

    fn last_state(&self) -> Option<PlayerState> {
        self.last.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    fn show(&self, state: &PlayerState) {
        let track = state.current.and_then(|id| self.tracks.find(id));
        let title = WindowTitle::format(track.as_ref(), state.playing);
        if let Err(error) = self.target.set_title(&title) {
            warn!(%error, "cannot set the window title");
        }
    }
}
