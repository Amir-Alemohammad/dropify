//! Debounce, polling and timeout durations.
/// Seconds in a day.
pub const SECONDS_PER_DAY: i64 = 86_400;
/// Nanoseconds in a millisecond.
pub const NANOS_PER_MILLI: u128 = 1_000_000;
/// Nanoseconds in a second.
pub const NANOS_PER_SECOND: u128 = 1_000_000_000;
/// Previous restarts the current track when it has played longer than this (FR-005-7).
pub const PREVIOUS_RESTART_THRESHOLD: std::time::Duration = std::time::Duration::from_secs(3);
