//! Size and count limits.

/// Smallest file (bytes) the scanner treats as music.
pub const MIN_AUDIO_BYTES: u64 = 100 * 1024;
/// Folder levels below the watched folder that are scanned (the root itself is level 0).
pub const SCAN_MAX_DEPTH: usize = 2;
/// Bytes read from an `.ogg` file to tell Vorbis from Opus.
pub const OGG_PROBE_BYTES: usize = 4 * 1024;
/// Bytes hashed from each end of a file when fingerprinting it.
pub const FINGERPRINT_CHUNK: usize = 64 * 1024;
