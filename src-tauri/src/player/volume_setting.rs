use crate::constants::limits::{PLAYER_VOLUME_DEFAULT, PLAYER_VOLUME_MAX};
use crate::errors::AppError;

/// The volume level the owner chose and whether it is muted (FR-005-10).
#[derive(Debug, Clone, Copy)]
pub(super) struct VolumeSetting {
    level: u8,
    muted: bool,
}

impl Default for VolumeSetting {
    fn default() -> Self {
        Self {
            level: PLAYER_VOLUME_DEFAULT,
            muted: false,
        }
    }
}

impl VolumeSetting {
    pub(super) fn level(self) -> u8 {
        self.level
    }

    pub(super) fn is_muted(self) -> bool {
        self.muted
    }

    /// Sets the level; anything above the maximum is refused.
    pub(super) fn set_level(&mut self, level: u8) -> Result<(), AppError> {
        if level > PLAYER_VOLUME_MAX {
            return Err(AppError::InvalidInput(format!(
                "the volume must be 0-{PLAYER_VOLUME_MAX}, got {level}"
            )));
        }
        self.level = level;
        Ok(())
    }

    pub(super) fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    pub(super) fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }

    /// The level the engine plays at: silent while muted.
    pub(super) fn audible_level(self) -> f32 {
        if self.muted {
            0.0
        } else {
            f32::from(self.level)
        }
    }
}
