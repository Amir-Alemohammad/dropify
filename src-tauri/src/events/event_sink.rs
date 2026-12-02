use serde_json::Value;
use tauri::{AppHandle, Emitter};

/// Destination for serialized events. Abstracts the Tauri handle so the
/// emitter can be tested without a running app.
pub trait EventSink: Send + Sync {
    fn send(&self, name: &str, payload: Value) -> Result<(), String>;
}

impl EventSink for AppHandle {
    fn send(&self, name: &str, payload: Value) -> Result<(), String> {
        self.emit(name, payload).map_err(|error| error.to_string())
    }
}
