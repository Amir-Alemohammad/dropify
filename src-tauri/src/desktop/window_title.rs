use crate::constants::window_title::{APP_NAME, APP_SEPARATOR, ARTIST_SEPARATOR};
use crate::types::Track;

/// The text of the window title: the playing track, or the app name.
pub struct WindowTitle;

impl WindowTitle {
    /// "<title> — <artist> · Dropify" while `playing`; without an artist, as the player bar
    /// shows it, "<title> · Dropify". Paused, stopped or nothing loaded: "Dropify".
    pub fn format(track: Option<&Track>, playing: bool) -> String {
        match track {
            Some(track) if playing => Self::playing(track),
            _ => APP_NAME.to_owned(),
        }
    }

    fn playing(track: &Track) -> String {
        let title = track.title.as_deref().unwrap_or(&track.file_name);
        match track.artist.as_deref().filter(|artist| !artist.is_empty()) {
            Some(artist) => {
                format!("{title}{ARTIST_SEPARATOR}{artist}{APP_SEPARATOR}{APP_NAME}")
            }
            None => format!("{title}{APP_SEPARATOR}{APP_NAME}"),
        }
    }
}
