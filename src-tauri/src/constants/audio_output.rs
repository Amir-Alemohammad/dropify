//! How the audio output reacts to errors from the sound system.

use rodio::CpalErrorKind;

/// Stream errors that are only a glitch: an underrun, or a refused real-time priority. Every
/// other error, a reroute to another device included, pauses playback (FR-005-14).
pub const RECOVERABLE_STREAM_ERRORS: [CpalErrorKind; 2] =
    [CpalErrorKind::Xrun, CpalErrorKind::RealtimeDenied];
