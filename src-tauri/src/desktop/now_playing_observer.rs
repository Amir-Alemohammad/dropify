use std::sync::{Arc, Mutex, PoisonError};

use super::{CoreObserver, NotificationSender, NotificationText, TrackLookup};
use crate::settings::SettingsStore;
use crate::types::{CoreEvent, PlayerState, TrackId};
use crate::watcher::WindowFocus;

/// Announces each library track that starts playing (FR-009-8), when `notify_now_playing` is
/// on and the window is not in front. A `CoreEventHub` observer, so it works with no WebView.
/// A track is announced once, when it first plays: pausing and resuming it, or a restored
/// paused track, say nothing.
pub struct NowPlayingObserver {
    sender: Arc<dyn NotificationSender>,
    settings: Arc<SettingsStore>,
    focus: Arc<dyn WindowFocus>,
    tracks: Arc<dyn TrackLookup>,
    /// The last track seen playing, announced or not.
    last: Mutex<Option<TrackId>>,
}

impl NowPlayingObserver {
    pub fn new(
        sender: Arc<dyn NotificationSender>,
        settings: Arc<SettingsStore>,
        focus: Arc<dyn WindowFocus>,
        tracks: Arc<dyn TrackLookup>,
    ) -> Self {
        Self {
            sender,
            settings,
            focus,
            tracks,
            last: Mutex::new(None),
        }
    }

    fn player_changed(&self, state: &PlayerState) {
        let Some(id) = state.current.filter(|_| state.playing) else {
            return;
        };
        if self.started(id) && self.wanted() {
            self.announce(id);
        }
    }

    /// Records `id` as playing; true when it was not the track playing before.
    fn started(&self, id: TrackId) -> bool {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        last.replace(id) != Some(id)
    }

    /// The setting is read here, not from a listener's snapshot (R112).
    fn wanted(&self) -> bool {
        self.settings.get().notify_now_playing && !self.focus.is_focused()
    }

    fn announce(&self, id: TrackId) {
        if let Some(track) = self.tracks.find(id) {
            self.sender.send(NotificationText::now_playing(&track));
        }
    }
}

impl CoreObserver for NowPlayingObserver {
    fn observe(&self, event: CoreEvent) {
        if let CoreEvent::Player(state) = event {
            self.player_changed(&state);
        }
    }
}
