use std::sync::{Arc, Mutex};

use tracing::warn;

use super::{TitleTarget, TrackLookup, WindowTitle};
use crate::types::PlayerState;

/// Turns a player state into the window title and shows it. It remembers the last state, so
/// a tag edit of the playing track or a new window can refresh the title without a new
/// player event.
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

    /// The lock is held while the title is shown, so a refresh from another thread can never
    /// show an older title after a newer one.
    pub fn apply(&self, state: &PlayerState) {
        let mut last = self.last.lock().unwrap_or_else(|p| p.into_inner());
        *last = Some(state.clone());
        self.show(state);
    }

    /// Shows the title of the last state again (a new window, or a tag edit of the loaded
    /// track); nothing before the first state.
    pub fn refresh(&self) {
        let last = self.last.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(state) = last.as_ref() {
            self.show(state);
        }
    }

    fn show(&self, state: &PlayerState) {
        let track = state.current.and_then(|id| self.tracks.find(id));
        let title = WindowTitle::format(track.as_ref(), state.playing);
        if let Err(error) = self.target.set_title(&title) {
            warn!(%error, "cannot set the window title");
        }
    }
}
