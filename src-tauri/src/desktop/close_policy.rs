use crate::types::CloseAction;

/// Decides what closing the main window does.
pub struct ClosePolicy;

impl ClosePolicy {
    /// Keeps playing in the background only while music plays and the user wants that;
    /// otherwise closing quits.
    pub fn decide(playing: bool, keep_playing_when_closed: bool) -> CloseAction {
        if playing && keep_playing_when_closed {
            CloseAction::Hide
        } else {
            CloseAction::Quit
        }
    }
}
