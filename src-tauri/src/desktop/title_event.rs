use crate::types::{LibraryChanged, PlayerState};

/// What the window title thread reacts to.
pub enum TitleEvent {
    Player(PlayerState),
    Library(LibraryChanged),
}
