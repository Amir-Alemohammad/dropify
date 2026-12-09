use std::path::PathBuf;

use crate::errors::AppError;

/// What the player asks of the audio engine thread.
///
/// The output can move on to the preloaded track up to one position interval before the
/// engine notices. A command arriving in that window first gets `NextStarted` for the new
/// track and then acts on it: a `Seek` lands in the new track at that offset. The player must
/// not apply such a seek again after `NextStarted`.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineCommand {
    /// Replaces whatever plays with `path`, held paused at `start_ms`. Answered at once with
    /// `Loaded`. At or past the end the file really has, the track is over: `Finished`.
    Load {
        path: PathBuf,
        start_ms: u64,
    },
    Play,
    Pause,
    /// Moves the current track to this position in milliseconds. At or past the end it acts
    /// as the end of the track.
    Seek(u64),
    /// Volume level from 0 to 100 on the perceptual curve.
    SetVolume(f32),
    /// The track to play after the current one, queued shortly before it ends. A different
    /// path or `None` replaces or cancels it, even once queued.
    Preload(Option<PathBuf>),
    /// Drops the current and queued tracks.
    Stop,
    Shutdown,
}

/// What the audio engine thread reports back.
#[derive(Debug)]
pub enum EngineEvent {
    /// The engine took a `Load`: every later event is about the track it loaded. Events
    /// before it are about whatever played before.
    Loaded,
    /// Position of the current track in milliseconds, sent while playing and after a seek.
    Position(u64),
    /// The current track ended and the preloaded one at this path took over.
    NextStarted(PathBuf),
    /// The current track ended and nothing follows; the engine is idle.
    Finished,
    /// The current track could not be played; the engine is idle.
    Error(AppError),
    /// The output device went away or cannot be opened; playback is paused at its position
    /// until the next `Play`.
    DeviceLost,
}
