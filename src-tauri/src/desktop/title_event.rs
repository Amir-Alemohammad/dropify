use crate::types::{LibraryChanged, PlayerState};

/// What the window title thread reacts to.
pub enum TitleEvent {
    Player(PlayerState),
    Library(LibraryChanged),
    /// A new main window was created: show the last title on it.
    Refresh,
}
