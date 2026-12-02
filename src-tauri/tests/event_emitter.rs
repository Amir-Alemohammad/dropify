use std::sync::{Arc, Mutex};

use dropify_lib::events::{EventEmitter, EventSink};
use serde_json::{json, Value};

#[derive(Default)]
struct RecordingSink {
    sent: Mutex<Vec<(String, Value)>>,
    fail: bool,
}

impl EventSink for RecordingSink {
    fn send(&self, name: &str, payload: Value) -> Result<(), String> {
        if self.fail {
            return Err("no window".into());
        }
        self.sent.lock().unwrap().push((name.into(), payload));
        Ok(())
    }
}

#[test]
fn emit_forwards_name_and_serialized_payload() {
    let sink = Arc::new(RecordingSink::default());
    let emitter = EventEmitter::new(sink.clone());

    emitter.emit("settings:changed", &json!({ "volume": 3 }));

    let sent = sink.sent.lock().unwrap();
    assert_eq!(
        sent.as_slice(),
        [("settings:changed".into(), json!({ "volume": 3 }))]
    );
}

#[test]
fn emit_swallows_sink_failure() {
    let emitter = EventEmitter::new(Arc::new(RecordingSink {
        fail: true,
        ..Default::default()
    }));

    emitter.emit("settings:changed", &json!({}));
}
