//! Text the player shows when a track cannot be played (FR-005-12).

/// Starts "Couldn't play <title>: <reason>".
pub const PLAY_FAILED_PREFIX: &str = "Couldn't play ";
/// Between the title and the reason.
pub const PLAY_FAILED_SEPARATOR: &str = ": ";
/// Short reason for a file that is damaged or cut short.
pub const REASON_DAMAGED: &str = "the file is damaged or incomplete";
/// Short reason for a codec the player cannot decode.
pub const REASON_UNSUPPORTED: &str = "the audio format is not supported";
/// Short reason for a file that cannot be read.
pub const REASON_UNREADABLE: &str = "the file cannot be read";
