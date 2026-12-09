use std::path::PathBuf;

/// What the player asks of the audio engine thread.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineCommand {
    /// Replaces whatever plays with `path`, held paused at `start_ms`.
    Load {
        path: PathBuf,
        start_ms: u64,
    },
    Play,
    Pause,
    /// Moves the current track to this position in milliseconds.
    Seek(u64),
    /// Volume level from 0 to 100 on the perceptual curve.
    SetVolume(f32),
    /// The track to queue behind the current one shortly before it ends; `None` cancels a
    /// track not yet queued.
    Preload(Option<PathBuf>),
    /// Drops the current and queued tracks.
    Stop,
    Shutdown,
}

/// What the audio engine thread reports back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineEvent {
    /// Position of the current track in milliseconds, sent while playing and after a seek.
    Position(u64),
    /// The current track ended and the preloaded one took over without a gap.
    NextStarted,
    /// The current track ended and nothing follows; the engine is idle.
    Finished,
    /// The current track could not be played; the engine is idle.
    Error(String),
    /// The output device went away; playback is paused until the next `Play`.
    DeviceLost,
}
