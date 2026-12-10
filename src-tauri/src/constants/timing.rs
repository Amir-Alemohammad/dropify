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
/// The session is saved this long after the last volume or mute change, playing or not, so a
/// slider drag writes once and the level survives a shutdown (R105).
pub const VOLUME_SAVE_DELAY: std::time::Duration = std::time::Duration::from_secs(1);
/// How often a pending volume save is checked.
pub const VOLUME_SAVE_CHECK_INTERVAL: std::time::Duration = std::time::Duration::from_millis(250);
/// [`VOLUME_SAVE_DELAY`] in volume-save checks.
pub const VOLUME_SAVE_DELAY_TICKS: u32 =
    (VOLUME_SAVE_DELAY.as_millis() / VOLUME_SAVE_CHECK_INTERVAL.as_millis()) as u32;
/// A downloaded file must keep the same size this long before it is listed (FR-004-2).
pub const SETTLE_STABLE_FOR: std::time::Duration = std::time::Duration::from_secs(3);
/// A file found by polling (no events, so no close is ever seen) that does not decode is listed
/// once its size has not changed this long (R104).
pub const SETTLE_POLLED_UNDECODABLE_AFTER: std::time::Duration = std::time::Duration::from_secs(60);
/// A download that has not settled this long after it was first seen is given up on.
pub const SETTLE_GIVE_UP_AFTER: std::time::Duration = std::time::Duration::from_secs(10 * 60);
/// New tracks found within this window are announced together in one notification.
pub const NEW_TRACKS_GROUP_WINDOW: std::time::Duration = std::time::Duration::from_secs(10);
/// How often the folder is rescanned when the OS watcher is unavailable.
pub const POLL_FALLBACK_INTERVAL: std::time::Duration = std::time::Duration::from_secs(60);
/// A track keeps its "New" badge at most this long.
pub const NEW_BADGE_MAX_AGE: std::time::Duration = std::time::Duration::from_secs(7 * 86_400);
/// How often the folder watcher checks its downloads and the folder itself.
pub const WATCH_TICK: std::time::Duration = std::time::Duration::from_millis(500);
/// File-system events closer together than this are merged before the watcher sees them.
pub const WATCH_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(200);
