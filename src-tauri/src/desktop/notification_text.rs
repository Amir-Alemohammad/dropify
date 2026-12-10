use crate::constants::notifications::{
    NEEDS_NAME_SUFFIX, NEW_TRACKS_MANY_SUFFIX, NEW_TRACKS_TITLE, NOW_PLAYING_TITLE,
    TITLE_ARTIST_SEPARATOR,
};
use crate::types::{NotificationMessage, Track};

/// The text of Dropify's desktop notifications. The new-download text follows the same rules
/// as the UI's toast (`NewTracksMessage`).
pub struct NotificationText;

impl NotificationText {
    /// One download by name, or the number of downloads.
    pub fn new_tracks(tracks: &[Track]) -> NotificationMessage {
        let body = match tracks {
            [track] => Self::new_track(track),
            _ => format!("{} {NEW_TRACKS_MANY_SUFFIX}", tracks.len()),
        };
        Self::message(NEW_TRACKS_TITLE, body)
    }

    /// The track that started playing.
    pub fn now_playing(track: &Track) -> NotificationMessage {
        Self::message(NOW_PLAYING_TITLE, Self::name(track))
    }

    fn new_track(track: &Track) -> String {
        if track.needs_tags {
            format!("{}{NEEDS_NAME_SUFFIX}", track.file_name)
        } else {
            Self::name(track)
        }
    }

    /// "Title — Artist", the title alone, or the file name when there is no title.
    fn name(track: &Track) -> String {
        let title = track.title.as_deref().unwrap_or(&track.file_name);
        match &track.artist {
            Some(artist) => format!("{title}{TITLE_ARTIST_SEPARATOR}{artist}"),
            None => title.to_owned(),
        }
    }

    fn message(title: &str, body: String) -> NotificationMessage {
        NotificationMessage {
            title: title.to_owned(),
            body,
        }
    }
}
