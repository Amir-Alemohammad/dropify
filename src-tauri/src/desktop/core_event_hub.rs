use std::sync::{Arc, Mutex, PoisonError};

use serde::de::DeserializeOwned;
use serde_json::Value;
use tracing::{info, warn};

use super::{CoreObserver, ObserverThread};
use crate::constants::events::{LIBRARY_CHANGED, PLAYER_POSITION, PLAYER_STATE};
use crate::events::EventSink;
use crate::types::{CoreEvent, LibraryChanged, PlayerPosition, PlayerState, TrackId};

/// The one event-sink decorator the desktop observers hang on (R113). Each event they need
/// is parsed once here, turned into a `CoreEvent` and queued for every observer; then the
/// event goes on to the UI. The core drives the observers, so they work with no WebView.
pub struct CoreEventHub {
    inner: Arc<dyn EventSink>,
    observers: Mutex<Vec<ObserverThread>>,
    /// The library track loaded, from the last `player:state`: a `library:changed` matters
    /// to the observers only when it touches it.
    current: Mutex<Option<TrackId>>,
}

impl CoreEventHub {
    pub fn new(inner: Arc<dyn EventSink>) -> Self {
        Self {
            inner,
            observers: Mutex::new(Vec::new()),
            current: Mutex::new(None),
        }
    }

    /// Starts `observer` on its own thread named `name`; it gets every later event.
    pub fn register(&self, name: &str, observer: Arc<dyn CoreObserver>) {
        if let Some(thread) = ObserverThread::spawn(name, observer) {
            self.lock_observers().push(thread);
        }
    }

    /// Queues an event that did not come from the event stream (the window was created).
    pub fn publish(&self, event: CoreEvent) {
        self.fan_out(event);
    }

    fn core_event(&self, name: &str, payload: &Value) -> Option<CoreEvent> {
        match name {
            PLAYER_STATE => self.player_state(payload),
            PLAYER_POSITION => Self::read::<PlayerPosition>(name, payload)
                .map(|position| CoreEvent::Position(position.position_ms)),
            LIBRARY_CHANGED => self.library_changed(payload),
            _ => None,
        }
    }

    fn player_state(&self, payload: &Value) -> Option<CoreEvent> {
        let state = Self::read::<PlayerState>(PLAYER_STATE, payload)?;
        *self.lock_current() = state.current;
        Some(CoreEvent::Player(state))
    }

    /// Read only while a library track is loaded, and passed on only when it touches it.
    fn library_changed(&self, payload: &Value) -> Option<CoreEvent> {
        let current = (*self.lock_current())?;
        let change = Self::read::<LibraryChanged>(LIBRARY_CHANGED, payload)?;
        change
            .touches(current)
            .then_some(CoreEvent::CurrentTrackEdited(current))
    }

    fn read<T: DeserializeOwned>(name: &str, payload: &Value) -> Option<T> {
        T::deserialize(payload)
            .inspect_err(|error| warn!(event = name, %error, "cannot read the event"))
            .ok()
    }

    /// Queues the event for each observer and forgets the ones that have ended.
    fn fan_out(&self, event: CoreEvent) {
        self.lock_observers().retain(|observer| {
            let alive = observer.send(event.clone());
            if !alive {
                info!(observer = observer.name(), "observer ended");
            }
            alive
        });
    }

    fn has_observers(&self) -> bool {
        !self.lock_observers().is_empty()
    }

    fn lock_observers(&self) -> std::sync::MutexGuard<'_, Vec<ObserverThread>> {
        self.observers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_current(&self) -> std::sync::MutexGuard<'_, Option<TrackId>> {
        self.current.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl EventSink for CoreEventHub {
    fn send(&self, name: &str, payload: Value) -> Result<(), String> {
        if self.has_observers() {
            if let Some(event) = self.core_event(name, &payload) {
                self.fan_out(event);
            }
        }
        self.inner.send(name, payload)
    }
}
