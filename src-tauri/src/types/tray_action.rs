use crate::constants::tray::{TRAY_NEXT_ID, TRAY_PLAY_ID, TRAY_QUIT_ID, TRAY_SHOW_ID};

/// What a tray menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    PlayPause,
    Next,
    Show,
    Quit,
}

impl TrayAction {
    /// The action of the menu item with `id`; `None` for an id that is not Dropify's.
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            TRAY_PLAY_ID => Some(Self::PlayPause),
            TRAY_NEXT_ID => Some(Self::Next),
            TRAY_SHOW_ID => Some(Self::Show),
            TRAY_QUIT_ID => Some(Self::Quit),
            _ => None,
        }
    }
}
