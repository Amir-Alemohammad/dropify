use crate::types::{LibraryChanged, PlayerState};

/// What the MPRIS thread reacts to.
pub enum MprisEvent {
    Player(PlayerState),
    /// The position the player reports while playing.
    Position(u64),
    Library(LibraryChanged),
}
