use std::sync::{Arc, OnceLock};

use super::{CoreObserver, TitleTarget, TitleUpdater, TrackLookup};
use crate::types::CoreEvent;

/// Keeps the window title in step with `player:state` and with a tag edit of the playing
/// track. A `CoreEventHub` observer: the core drives the title, so it follows the track with
/// no WebView (spec 009), and the player never waits for the window system or the library
/// lookup, which run on the observer's thread.
pub struct TitleSyncSink {
    target: Arc<dyn TitleTarget>,
    /// Set by [`Self::bind`]: the library does not exist yet when the sink is created.
    updater: OnceLock<TitleUpdater>,
}

impl TitleSyncSink {
    pub fn new(target: Arc<dyn TitleTarget>) -> Self {
        Self {
            target,
            updater: OnceLock::new(),
        }
    }

    /// Starts following the player once tracks can be looked up. Binding twice keeps the first.
    pub fn bind(&self, tracks: Arc<dyn TrackLookup>) {
        let _ = self
            .updater
            .set(TitleUpdater::new(tracks, self.target.clone()));
    }

    /// Shows the last title again, for a main window created after it was set (the
    /// recreated window starts with the configured title).
    pub fn refresh(&self) {
        if let Some(updater) = self.updater.get() {
            updater.refresh();
        }
    }
}

impl CoreObserver for TitleSyncSink {
    fn observe(&self, event: CoreEvent) {
        let Some(updater) = self.updater.get() else {
            return;
        };
        match event {
            CoreEvent::Player(state) => updater.apply(&state),
            CoreEvent::CurrentTrackEdited(_) => updater.refresh(),
            CoreEvent::Position(_) => {}
        }
    }
}
