//! Debounce, polling and timeout durations.
/// Seconds in a day.
pub const SECONDS_PER_DAY: i64 = 86_400;
/// Nanoseconds in a millisecond.
pub const NANOS_PER_MILLI: u128 = 1_000_000;
/// Nanoseconds in a second.
pub const NANOS_PER_SECOND: u128 = 1_000_000_000;
/// Previous restarts the current track when it has played longer than this (FR-005-7).
pub const PREVIOUS_RESTART_THRESHOLD: std::time::Duration = std::time::Duration::from_secs(3);
/// How often the audio engine reports the playback position while playing (FR-005-11).
pub const POSITION_EVENT_INTERVAL: std::time::Duration = std::time::Duration::from_millis(250);
/// The next track is opened and queued behind the current one when this much is left, so the
/// two follow without a gap (FR-005-9).
pub const PRELOAD_BEFORE_END: std::time::Duration = std::time::Duration::from_secs(2);
