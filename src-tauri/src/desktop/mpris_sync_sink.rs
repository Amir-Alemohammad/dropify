use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};

use serde::de::DeserializeOwned;
use serde_json::Value;
use tracing::warn;

use super::mpris_event::MprisEvent;
use super::{MprisApp, MprisBridge, MprisPlayer, TrackLookup};
use crate::constants::events::{LIBRARY_CHANGED, PLAYER_POSITION, PLAYER_STATE};
use crate::events::EventSink;
use crate::types::{LibraryChanged, PlayerPosition, PlayerState};

/// An event sink that also passes player and library events to the MPRIS bridge, so the
/// sound menu follows the player with no WebView (spec 009). The event goes on first; the
/// bridge gets a copy on its channel and never holds up the sender.
pub struct MprisSyncSink {
    inner: Arc<dyn EventSink>,
    /// Set by [`Self::bind`]: the player does not exist yet when the sink is created.
    events: OnceLock<Mutex<Sender<MprisEvent>>>,
}

impl MprisSyncSink {
    pub fn new(inner: Arc<dyn EventSink>) -> Self {
        Self {
            inner,
            events: OnceLock::new(),
        }
    }

    /// Starts the MPRIS bridge once the player and the library exist. Binding twice keeps
    /// the first.
    pub fn bind(
        &self,
        player: Arc<dyn MprisPlayer>,
        tracks: Arc<dyn TrackLookup>,
        app: Arc<dyn MprisApp>,
    ) {
        if self.events.get().is_some() {
            return;
        }
        if let Some(sender) = MprisBridge::spawn(player, tracks, app) {
            let _ = self.events.set(Mutex::new(sender));
        }
    }

    fn follow(&self, name: &str, payload: &Value) {
        let event = match name {
            PLAYER_STATE => Self::read::<PlayerState>(name, payload).map(MprisEvent::Player),
            PLAYER_POSITION => Self::read::<PlayerPosition>(name, payload)
                .map(|position| MprisEvent::Position(position.position_ms)),
            LIBRARY_CHANGED => Self::read::<LibraryChanged>(name, payload).map(MprisEvent::Library),
            _ => None,
        };
        if let Some(event) = event {
            self.queue(event);
        }
    }

    fn read<T: DeserializeOwned>(name: &str, payload: &Value) -> Option<T> {
        T::deserialize(payload)
            .inspect_err(|error| warn!(event = name, %error, "cannot read the event for MPRIS"))
            .ok()
    }

    fn queue(&self, event: MprisEvent) {
        if let Some(events) = self.events.get() {
            let sender = events.lock().unwrap_or_else(|p| p.into_inner());
            let _ = sender.send(event);
        }
    }
}

impl EventSink for MprisSyncSink {
    fn send(&self, name: &str, payload: Value) -> Result<(), String> {
        if self.events.get().is_some() {
            self.follow(name, &payload);
        }
        self.inner.send(name, payload)
    }
}
