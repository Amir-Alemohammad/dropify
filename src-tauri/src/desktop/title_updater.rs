use std::sync::Arc;

use tracing::warn;

use super::{TitleTarget, TrackLookup, WindowTitle};
use crate::types::PlayerState;

/// Turns a player state into the window title and shows it.
pub struct TitleUpdater {
    tracks: Arc<dyn TrackLookup>,
    target: Arc<dyn TitleTarget>,
}

impl TitleUpdater {
    pub fn new(tracks: Arc<dyn TrackLookup>, target: Arc<dyn TitleTarget>) -> Self {
        Self { tracks, target }
    }

    pub fn apply(&self, state: &PlayerState) {
        let track = state.current.and_then(|id| self.tracks.find(id));
        let title = WindowTitle::format(track.as_ref(), state.playing);
        if let Err(error) = self.target.set_title(&title) {
            warn!(%error, "cannot set the window title");
        }
    }
}
