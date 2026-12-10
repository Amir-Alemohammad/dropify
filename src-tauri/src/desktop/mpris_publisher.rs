use std::sync::Arc;

use mpris_server::Property;

use super::{
    MprisMetadataMapper, MprisPropertyCache, MprisSignals, MprisStateView, SeekDetector,
    TrackLookup,
};
use crate::types::{CoreEvent, PlayerState, TrackId};

/// Tells MPRIS clients what changed: `PropertiesChanged` for the player properties that
/// differ from the last ones sent, then `Seeked` when the position jumped.
pub struct MprisPublisher {
    signals: Box<dyn MprisSignals>,
    tracks: Arc<dyn TrackLookup>,
    cache: MprisPropertyCache,
    seeks: SeekDetector,
    last: Option<PlayerState>,
}

impl MprisPublisher {
    /// `initial` is the player state when the server started; clients read it themselves,
    /// so it is only remembered, not sent.
    pub fn new(
        signals: Box<dyn MprisSignals>,
        tracks: Arc<dyn TrackLookup>,
        initial: Option<PlayerState>,
    ) -> Self {
        let mut publisher = Self {
            signals,
            tracks,
            cache: MprisPropertyCache::new(),
            seeks: SeekDetector::new(),
            last: None,
        };
        if let Some(state) = initial {
            publisher.seeks.state(&state);
            publisher.cache.changes(publisher.properties(&state));
            publisher.last = Some(state);
        }
        publisher
    }

    pub fn handle(&mut self, event: CoreEvent) {
        match event {
            CoreEvent::Player(state) => self.player_changed(state),
            CoreEvent::Position(position_ms) => self.seeks.position(position_ms),
            CoreEvent::CurrentTrackEdited(id) => self.track_edited(id),
            CoreEvent::WindowCreated | CoreEvent::SettingsChanged => {}
        }
    }

    fn player_changed(&mut self, state: PlayerState) {
        let seeked = self.seeks.state(&state);
        self.publish(&state);
        if let Some(position_ms) = seeked {
            self.signals.seeked(MprisMetadataMapper::time(position_ms));
        }
        self.last = Some(state);
    }

    /// A tag edit of the loaded track changes its metadata.
    fn track_edited(&mut self, id: TrackId) {
        let Some(state) = self.last.clone() else {
            return;
        };
        if state.current == Some(id) {
            self.publish(&state);
        }
    }

    fn publish(&mut self, state: &PlayerState) {
        let changed = self.cache.changes(self.properties(state));
        if !changed.is_empty() {
            self.signals.properties_changed(changed);
        }
    }

    fn properties(&self, state: &PlayerState) -> Vec<Property> {
        let track = state.current.and_then(|id| self.tracks.find(id));
        MprisStateView::properties(state, track.as_ref())
    }
}
