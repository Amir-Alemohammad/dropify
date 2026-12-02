use std::sync::atomic::{AtomicI64, Ordering};

use dropify_lib::constants::timing::SECONDS_PER_DAY;
use dropify_lib::library::Clock;

/// Clock that only moves when told to.
pub struct FakeClock(AtomicI64);

impl FakeClock {
    pub fn new(now: i64) -> Self {
        Self(AtomicI64::new(now))
    }

    pub fn advance_days(&self, days: i64) {
        self.0.fetch_add(days * SECONDS_PER_DAY, Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}
