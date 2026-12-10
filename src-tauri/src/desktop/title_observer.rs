use std::sync::{Arc, OnceLock};

use super::{CoreObserver, TitleTarget, TitleUpdater, TrackLookup};
use crate::types::CoreEvent;

/// Keeps the window title in step with `player:state` and with a tag edit of the playing
/// track. A `CoreEventHub` observer: the core drives the title, so it follows the track with
/// no WebView (spec 009), and the player never waits for the window system or the library
/// lookup, which run on the observer's thread.
pub struct TitleObserver {
    target: Arc<dyn TitleTarget>,
    /// Set by [`Self::bind`]: the library does not exist yet when the sink is created.
    updater: OnceLock<TitleUpdater>,
}

impl TitleObserver {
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
}

impl CoreObserver for TitleObserver {
    fn observe(&self, event: CoreEvent) {
        let Some(updater) = self.updater.get() else {
            return;
        };
        match event {
            CoreEvent::Player(state) => updater.apply(&state),
            // A tag edit of the playing track, or a new window that starts with the configured
            // title: show the last title again.
            CoreEvent::CurrentTrackEdited(_) | CoreEvent::WindowCreated => updater.refresh(),
            CoreEvent::Position(_) | CoreEvent::SettingsChanged => {}
        }
    }
}
