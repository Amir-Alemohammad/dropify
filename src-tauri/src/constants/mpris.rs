//! The MPRIS player Dropify exports on the session bus (FR-009-1).

/// The end of the bus name `org.mpris.MediaPlayer2.dropify`.
pub const MPRIS_BUS_NAME_SUFFIX: &str = "dropify";
/// The player name the sound menu shows.
pub const MPRIS_IDENTITY: &str = "Dropify";
/// The `.desktop` file name without its extension, for the sound menu icon.
pub const MPRIS_DESKTOP_ENTRY: &str = "dropify";
/// Start of a library track's `mpris:trackid` object path; the track id follows.
pub const MPRIS_TRACK_ID_PREFIX: &str = "/app/dropify/track/";
/// `mpris:trackid` of a file played from outside the library.
pub const MPRIS_EXTERNAL_TRACK_ID: &str = "/app/dropify/track/external";
/// A position that differs from the last known one by more than this is a seek.
pub const MPRIS_SEEK_TOLERANCE_MS: u64 = 1_000;
/// MPRIS volume of the loudest level (100).
pub const MPRIS_FULL_VOLUME: f64 = 1.0;
/// The highest player volume level.
pub const MPRIS_MAX_VOLUME_LEVEL: u8 = 100;
/// The only playback rate Dropify plays at.
pub const MPRIS_PLAYBACK_RATE: f64 = 1.0;
/// `LoopStatus` set from the bus cycles the repeat mode at most this many times.
pub const MPRIS_REPEAT_MODES: usize = 3;
