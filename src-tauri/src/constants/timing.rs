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
/// The output stream is released after playback has been paused or idle this long, so the
/// sound server (and a Bluetooth link) can sleep; `Play` opens it again.
pub const OUTPUT_IDLE_RELEASE: std::time::Duration = std::time::Duration::from_secs(10);
/// [`OUTPUT_IDLE_RELEASE`] in engine clock ticks.
pub const OUTPUT_IDLE_RELEASE_TICKS: u32 =
    (OUTPUT_IDLE_RELEASE.as_millis() / POSITION_EVENT_INTERVAL.as_millis()) as u32;
/// A step between two position reports longer than this is a jump (a seek, or a track change
/// the player had not seen yet), not time heard.
pub const LISTEN_STEP_MAX: std::time::Duration = std::time::Duration::from_secs(1);
/// How often a playing session is saved, so a crash loses little (FR-005-16).
pub const SESSION_AUTOSAVE_INTERVAL: std::time::Duration = std::time::Duration::from_secs(15);
