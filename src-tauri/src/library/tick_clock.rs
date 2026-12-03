/// Monotonic millisecond clock, injectable so throttling tests need not sleep.
pub trait TickClock: Send + Sync {
    /// Milliseconds since an arbitrary fixed start.
    fn now_ms(&self) -> u64;
}
