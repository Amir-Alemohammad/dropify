use std::time::Instant;

use super::TickClock;

/// The real monotonic clock.
pub struct SystemTickClock {
    start: Instant,
}

impl SystemTickClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Default for SystemTickClock {
    fn default() -> Self {
        Self::new()
    }
}

impl TickClock for SystemTickClock {
    fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
}
