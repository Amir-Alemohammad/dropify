use std::sync::Arc;

use serde::Serialize;
use tracing::warn;

use super::EventSink;

/// Pushes backend events to the UI. Failures are logged and swallowed so the
/// core keeps working when no window exists.
#[derive(Clone)]
pub struct EventEmitter {
    sink: Arc<dyn EventSink>,
}

impl EventEmitter {
    pub fn new(sink: Arc<dyn EventSink>) -> Self {
        Self { sink }
    }

    pub fn emit<T: Serialize>(&self, name: &str, payload: &T) {
        let value = match serde_json::to_value(payload) {
            Ok(value) => value,
            Err(error) => {
                warn!(event = name, %error, "cannot serialize event payload");
                return;
            }
        };
        if let Err(error) = self.sink.send(name, value) {
            warn!(event = name, %error, "cannot emit event");
        }
    }
}

impl std::fmt::Debug for EventEmitter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventEmitter").finish_non_exhaustive()
    }
}
