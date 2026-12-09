//! Names of the threads Dropify starts.

/// The thread that owns the audio output and plays tracks.
pub const AUDIO_THREAD_NAME: &str = "dropify-audio";
/// The thread that drains the audio engine's events into the player.
pub const PLAYER_EVENTS_THREAD_NAME: &str = "dropify-player-events";
