use std::sync::{Arc, Mutex};

use super::TickClock;

/// Decides which progress updates go out: at most `max_per_sec` per second, plus the final one.
pub struct ProgressThrottle {
    min_gap_ms: u64,
    clock: Arc<dyn TickClock>,
    last_sent_ms: Mutex<Option<u64>>,
}

impl ProgressThrottle {
    pub fn new(max_per_sec: u32, clock: Arc<dyn TickClock>) -> Self {
        Self {
            min_gap_ms: 1000 / u64::from(max_per_sec.max(1)),
            clock,
            last_sent_ms: Mutex::new(None),
        }
    }

    /// True when this update should be sent. The final update is always sent.
    pub fn should_send(&self, is_final: bool) -> bool {
        let now = self.clock.now_ms();
        let mut last = self
            .last_sent_ms
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let due = last.is_none_or(|sent| now.saturating_sub(sent) >= self.min_gap_ms);
        if due || is_final {
            *last = Some(now);
            return true;
        }
        false
    }
}
