use std::sync::{Arc, Mutex, MutexGuard};

use super::new_track_group::NewTrackGroup;
use super::{NewTrackNotifier, NewTracksSink, WindowFocus};
use crate::constants::events::LIBRARY_NEW_TRACKS;
use crate::constants::timing::NEW_TRACKS_GROUP_WINDOW;
use crate::events::EventEmitter;
use crate::library::{TickClock, TrackCatalog};
use crate::settings::SettingsStore;
use crate::types::{NewTracks, Track, TrackId};

/// Groups the tracks that watcher scans add and announces each group once: a
/// `library:new-tracks` event for the UI's toast, and a desktop notification when the user
/// enabled it and the window is not in front (FR-004-5..7). A group closes
/// `NEW_TRACKS_GROUP_WINDOW` after its first track.
pub struct NewTrackAnnouncer {
    group: Mutex<Option<NewTrackGroup>>,
    catalog: Arc<TrackCatalog>,
    events: EventEmitter,
    settings: Arc<SettingsStore>,
    notifier: Arc<dyn NewTrackNotifier>,
    focus: Arc<dyn WindowFocus>,
    clock: Arc<dyn TickClock>,
}

impl NewTrackAnnouncer {
    pub fn new(
        catalog: Arc<TrackCatalog>,
        events: EventEmitter,
        settings: Arc<SettingsStore>,
        notifier: Arc<dyn NewTrackNotifier>,
        focus: Arc<dyn WindowFocus>,
        clock: Arc<dyn TickClock>,
    ) -> Self {
        Self {
            group: Mutex::new(None),
            catalog,
            events,
            settings,
            notifier,
            focus,
            clock,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<NewTrackGroup>> {
        self.group
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The group, when its window has passed; the next download starts a new one.
    fn take_due(&self) -> Option<NewTrackGroup> {
        let mut slot = self.lock();
        let due = slot
            .as_ref()
            .is_some_and(|group| group.is_due(self.clock.now_ms(), NEW_TRACKS_GROUP_WINDOW));
        if due {
            slot.take()
        } else {
            None
        }
    }

    /// The tracks still in the library, in arrival order.
    fn present(&self, ids: Vec<TrackId>) -> Vec<Track> {
        ids.into_iter()
            .filter_map(|id| self.catalog.track(id).ok())
            .collect()
    }

    fn announce(&self, tracks: Vec<Track>) {
        if self.should_notify() {
            self.notifier.notify(&tracks);
        }
        self.events.emit(LIBRARY_NEW_TRACKS, &NewTracks { tracks });
    }

    fn should_notify(&self) -> bool {
        self.settings.get().notify_new_downloads && !self.focus.is_focused()
    }
}

impl NewTracksSink for NewTrackAnnouncer {
    fn push(&self, ids: Vec<TrackId>) {
        let now = self.clock.now_ms();
        self.lock()
            .get_or_insert_with(|| NewTrackGroup::new(now))
            .add(ids);
    }

    fn tick(&self) {
        let Some(group) = self.take_due() else {
            return;
        };
        let tracks = self.present(group.into_ids());
        if !tracks.is_empty() {
            self.announce(tracks);
        }
    }
}
