//! Size and count limits.

/// Smallest file (bytes) the scanner treats as music.
pub const MIN_AUDIO_BYTES: u64 = 100 * 1024;
/// Folder levels below the watched folder that are scanned (the root itself is level 0).
pub const SCAN_MAX_DEPTH: usize = 2;
/// Bytes read from an `.ogg` file to tell Vorbis from Opus.
pub const OGG_PROBE_BYTES: usize = 4 * 1024;
/// Bytes hashed from each end of a file when fingerprinting it.
pub const FINGERPRINT_CHUNK: usize = 64 * 1024;
/// Days a vanished track stays in the library (hidden) before it is deleted for good.
pub const MISSING_RETENTION_DAYS: i64 = 90;
/// Files whose database writes are grouped into one transaction during a scan.
pub const SCAN_BATCH_FILES: usize = 200;
/// Longest side (pixels) of a cached cover thumbnail.
pub const COVER_SIZE_PX: u32 = 256;
/// JPEG quality (1-100) of a cached cover thumbnail.
pub const COVER_JPEG_QUALITY: u8 = 85;
/// Neutral dark background that transparent cover pixels are composited onto.
pub const COVER_BACKGROUND_RGB: [u8; 3] = [24, 24, 24];
/// Most `library:scan-progress` events sent to the UI per second (the last one always goes out).
pub const SCAN_PROGRESS_MAX_PER_SEC: u32 = 10;
/// How far (ms) a track may end before the length its container declares before playback
/// counts it as cut short.
pub const EARLY_END_TOLERANCE_MS: u64 = 1_000;
/// Packets kept before a seek target so the decoder can rebuild its bit reservoir.
pub const SEEK_REFERENCE_PACKETS: usize = 4;
/// Tracks of the rest of the context that a queue snapshot lists by default.
pub const QUEUE_SNAPSHOT_THEN_LIMIT: usize = 200;
/// Bytes read from the end of an MP3 beyond its last whole frame to find a frame cut short.
/// Larger than any MPEG audio frame.
pub const MP3_TAIL_SCAN_BYTES: usize = 8 * 1024;
/// Highest volume level; levels run from 0 (silent) to this.
pub const VOLUME_LEVEL_MAX: f32 = PLAYER_VOLUME_MAX as f32;
/// Ratio between full amplitude and the amplitude one step above silence on the volume curve
/// (100 = 40 dB of range): `amp = (range^(level/max) - 1) / (range - 1)`.
pub const VOLUME_CURVE_RANGE: f32 = 100.0;
/// Engine events waiting for the player before position updates are dropped (other events
/// wait for room).
pub const ENGINE_EVENT_CAPACITY: usize = 64;
/// Tracks in a row that may fail to play before playback stops (FR-005-12).
pub const MAX_CONSECUTIVE_FAILURES: u32 = 3;
/// Share of a track's length that must be heard for its play to count as completed
/// (FR-005-15).
pub const COMPLETED_PLAY_RATIO: f64 = 0.5;
/// Most characters (after trimming) a playlist name may have.
pub const PLAYLIST_NAME_MAX: usize = 80;
/// Loudest volume level the player accepts (the UI's 0-100 slider).
pub const PLAYER_VOLUME_MAX: u8 = 100;
/// Volume level of a fresh player.
pub const PLAYER_VOLUME_DEFAULT: u8 = 100;
