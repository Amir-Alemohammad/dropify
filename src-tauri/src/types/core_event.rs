use super::{PlayerState, TrackId};

/// A core event as the desktop observers (window title, MPRIS, tray, notifier and suspend
/// inhibitor) get it from `CoreEventHub`: parsed once, and reduced to what they use.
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
    /// The settings were saved: observers that follow a setting read it again (R112).
    SettingsChanged,
}
