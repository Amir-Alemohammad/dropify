use crate::app::ServiceHandle;
use crate::errors::AppError;
use crate::player::PlayerService;
use crate::types::PlaybackCommand;

/// The player calls the tray makes. They may block (the core lock, a library lookup), so
/// only `TrayPlayback`'s thread calls them.
pub trait TrayPlayer: Send + Sync {
    fn run(&self, command: PlaybackCommand) -> Result<(), AppError>;
}

impl TrayPlayer for ServiceHandle<PlayerService> {
    fn run(&self, command: PlaybackCommand) -> Result<(), AppError> {
        let player = self.service()?;
        match command {
            PlaybackCommand::TogglePlay => player.toggle_play(),
            PlaybackCommand::Next => player.next(),
        }
        .map(drop)
    }
}
