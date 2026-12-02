/// Source of the current time, injectable so tests need not sleep.
pub trait Clock: Send + Sync {
    /// Unix seconds.
    fn now(&self) -> i64;
}
