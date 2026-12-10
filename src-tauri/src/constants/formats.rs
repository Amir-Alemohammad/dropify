//! Supported audio formats and file extensions.

/// Lower-case extensions the library accepts.
pub const SUPPORTED_EXTENSIONS: [&str; 5] = ["mp3", "m4a", "flac", "ogg", "wav"];
/// Marker of an Opus stream inside an Ogg container (Opus is out of scope).
pub const OPUS_HEAD_MAGIC: &[u8] = b"OpusHead";
/// File-name patterns of partial downloads the watcher skips. Empty on purpose: Telegram
/// Desktop writes the final name from the start (see
/// `specs/004-folder-watcher/notes/telegram-download-naming.md`).
pub const IGNORED_TEMP_PATTERNS: &[&str] = &[];
