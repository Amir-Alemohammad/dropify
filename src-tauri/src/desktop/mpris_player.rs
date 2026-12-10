use crate::errors::AppError;
use crate::player::PlayerService;
use crate::types::{PlayerState, RepeatMode};

/// What the MPRIS bridge asks of the player. Abstracts `PlayerService` so the call mapping
/// can be tested without audio or a bus.
pub trait MprisPlayer: Send + Sync {
    fn state(&self) -> Result<PlayerState, AppError>;
    fn toggle_play(&self) -> Result<PlayerState, AppError>;
    fn play(&self) -> Result<PlayerState, AppError>;
    fn pause(&self) -> Result<PlayerState, AppError>;
    fn next(&self) -> Result<PlayerState, AppError>;
    fn previous(&self) -> Result<PlayerState, AppError>;
    fn seek(&self, position_ms: u64) -> Result<PlayerState, AppError>;
    fn set_volume(&self, volume: u8) -> Result<PlayerState, AppError>;
    fn set_shuffle(&self, shuffle: bool) -> Result<PlayerState, AppError>;
    fn set_repeat(&self, repeat: RepeatMode) -> Result<PlayerState, AppError>;
}

impl MprisPlayer for PlayerService {
    fn state(&self) -> Result<PlayerState, AppError> {
        self.get_player_state()
    }

    fn toggle_play(&self) -> Result<PlayerState, AppError> {
        PlayerService::toggle_play(self)
    }

    fn play(&self) -> Result<PlayerState, AppError> {
        PlayerService::play(self)
    }

    fn pause(&self) -> Result<PlayerState, AppError> {
        PlayerService::pause(self)
    }

    fn next(&self) -> Result<PlayerState, AppError> {
        PlayerService::next(self)
    }

    fn previous(&self) -> Result<PlayerState, AppError> {
        PlayerService::previous(self)
    }

    fn seek(&self, position_ms: u64) -> Result<PlayerState, AppError> {
        PlayerService::seek(self, position_ms)
    }

    fn set_volume(&self, volume: u8) -> Result<PlayerState, AppError> {
        PlayerService::set_volume(self, volume)
    }

    fn set_shuffle(&self, shuffle: bool) -> Result<PlayerState, AppError> {
        PlayerService::set_shuffle(self, shuffle)
    }

    fn set_repeat(&self, repeat: RepeatMode) -> Result<PlayerState, AppError> {
        PlayerService::set_repeat(self, repeat)
    }
}
