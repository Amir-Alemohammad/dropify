use crate::constants::limits::PLAYLIST_NAME_MAX;
use crate::errors::AppError;

/// The rule for playlist names (FR-007-2): trimmed, 1 to [`PLAYLIST_NAME_MAX`] characters,
/// any script. Duplicates are allowed.
pub struct PlaylistName;

impl PlaylistName {
    /// The trimmed name, or `AppError::InvalidName`.
    pub fn validate(raw: &str) -> Result<String, AppError> {
        let name = raw.trim();
        let length = name.chars().count();
        if length == 0 {
            return Err(AppError::InvalidName("the name is empty".into()));
        }
        if length > PLAYLIST_NAME_MAX {
            return Err(AppError::InvalidName(format!(
                "the name is longer than {PLAYLIST_NAME_MAX} characters"
            )));
        }
        Ok(name.to_owned())
    }
}
