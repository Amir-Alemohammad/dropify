//! Opening audio files from the file manager (FR-010-3).

/// Prefix of a command-line flag; flags are not files to open.
pub const FLAG_PREFIX: &[u8] = b"-";
/// Toast text when a launch names a file that is not an audio format Dropify plays.
pub const UNSUPPORTED_FILE_MESSAGE: &str =
    "Dropify can only open mp3, m4a, flac, ogg and wav files";
/// Toast text when a launch names a supported audio file that does not exist.
pub const MISSING_FILE_MESSAGE: &str = "This file is not there any more";
/// Event telling the UI a notice waits to be taken (`take_pending_notice`).
pub const NOTICE_PENDING_EVENT: &str = "app:notice-pending";
/// Starts the toast when a file that was asked for cannot be played.
pub const OPEN_FAILED_PREFIX: &str = "Couldn't open the file: ";
