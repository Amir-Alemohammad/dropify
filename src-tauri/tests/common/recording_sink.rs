use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use dropify_lib::events::EventSink;
use serde_json::Value;

/// Safety net only: every wait is for an event the test has already caused.
const WAIT: Duration = Duration::from_secs(10);

/// An event sink that keeps every event and lets a test wait for the ones it caused.
#[derive(Default)]
pub struct RecordingSink {
    sent: Mutex<Vec<(String, Value)>>,
    arrived: Condvar,
}

impl RecordingSink {
    /// Payloads of the events named `name`, oldest first.
    pub fn payloads(&self, name: &str) -> Vec<Value> {
        Self::named(&self.lock(), name)
    }

    pub fn count(&self, name: &str) -> usize {
        self.payloads(name).len()
    }

    /// Waits until the payloads of the events named `name` satisfy `done`, then returns them.
    pub fn wait_until(&self, name: &str, done: impl Fn(&[Value]) -> bool) -> Vec<Value> {
        let deadline = Instant::now() + WAIT;
        let mut sent = self.lock();
        loop {
            let payloads = Self::named(&sent, name);
            if done(&payloads) {
                return payloads;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(
                !left.is_zero(),
                "timed out waiting for {name}: {payloads:?}"
            );
            sent = self
                .arrived
                .wait_timeout(sent, left)
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .0;
        }
    }

    fn named(sent: &[(String, Value)], name: &str) -> Vec<Value> {
        sent.iter()
            .filter(|(sent_name, _)| sent_name == name)
            .map(|(_, payload)| payload.clone())
            .collect()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<(String, Value)>> {
        self.sent
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl EventSink for RecordingSink {
    fn send(&self, name: &str, payload: Value) -> Result<(), String> {
        self.lock().push((name.to_owned(), payload));
        self.arrived.notify_all();
        Ok(())
    }
}
