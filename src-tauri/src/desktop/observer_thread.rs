use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread;

use tracing::warn;

use super::CoreObserver;
use crate::types::CoreEvent;

/// The thread one `CoreObserver` runs on, fed by a channel. Sending never waits for the
/// observer; once the thread has ended (the observer stopped or panicked) sending fails.
pub struct ObserverThread {
    name: String,
    events: Sender<CoreEvent>,
}

impl ObserverThread {
    pub fn spawn(name: &str, observer: Arc<dyn CoreObserver>) -> Option<Self> {
        let (events, receiver) = mpsc::channel::<CoreEvent>();
        let spawned = thread::Builder::new().name(name.to_owned()).spawn(move || {
            if !observer.start() {
                return;
            }
            for event in receiver {
                observer.observe(event);
            }
        });
        match spawned {
            Ok(_) => Some(Self {
                name: name.to_owned(),
                events,
            }),
            Err(error) => {
                warn!(%error, observer = name, "cannot start the observer thread");
                None
            }
        }
    }

    /// Queues `event`; false once the observer has ended.
    pub fn send(&self, event: CoreEvent) -> bool {
        self.events.send(event).is_ok()
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}
