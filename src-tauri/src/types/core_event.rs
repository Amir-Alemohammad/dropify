use super::{PlayerState, TrackId};

/// A core event as the desktop observers (window title, MPRIS, and later the tray and the
/// notifier) get it from `CoreEventHub`: parsed once, and reduced to what they use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreEvent {
    /// `player:state`.
    Player(PlayerState),
    /// `player:position`: where the playing track is, in milliseconds.
    Position(u64),
    /// `library:changed` touched the loaded track (a tag edit, or the track was removed).
    CurrentTrackEdited(TrackId),
    /// The main window was created again (closed to the background, then shown): observers
    /// that put state on the window show it again.
    WindowCreated,
}
