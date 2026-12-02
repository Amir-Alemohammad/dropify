//! Supported audio formats and file extensions.

/// Lower-case extensions the library accepts.
pub const SUPPORTED_EXTENSIONS: [&str; 5] = ["mp3", "m4a", "flac", "ogg", "wav"];
/// Marker of an Opus stream inside an Ogg container (Opus is out of scope).
pub const OPUS_HEAD_MAGIC: &[u8] = b"OpusHead";
