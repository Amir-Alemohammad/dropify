use dropify_lib::desktop::NotificationText;
use dropify_lib::types::{AudioFormat, NameSource, Track, TrackId};

fn track(id: i64, title: Option<&str>, artist: Option<&str>, file_name: &str) -> Track {
    Track {
        id: TrackId(id),
        rel_path: file_name.into(),
        file_name: file_name.into(),
        format: AudioFormat::Mp3,
        duration_ms: 60_000,
        title: title.map(Into::into),
        title_source: NameSource::Tags,
        artist: artist.map(Into::into),
        artist_source: NameSource::Tags,
        album: None,
        cover_path: None,
        first_seen_at: 0,
        is_new: true,
        needs_tags: false,
        liked: false,
        liked_at: None,
        play_count: 0,
        last_error: None,
    }
}

fn needs_name(file_name: &str) -> Track {
    Track {
        needs_tags: true,
        ..track(2, None, None, file_name)
    }
}

#[test]
fn one_tagged_download_names_its_title_and_artist() {
    let message =
        NotificationText::new_tracks(&[track(1, Some("Bahar"), Some("Homayoun"), "x.mp3")]);
    assert_eq!(message.title, "New from Telegram");
    assert_eq!(message.body, "Bahar — Homayoun");
}

#[test]
fn one_download_with_no_artist_names_its_title() {
    let message = NotificationText::new_tracks(&[track(1, Some("Bahar"), None, "x.mp3")]);
    assert_eq!(message.body, "Bahar");
}

#[test]
fn one_download_that_needs_a_name_shows_its_file_name() {
    let message = NotificationText::new_tracks(&[needs_name("AUD-2024.mp3")]);
    assert_eq!(message.title, "New from Telegram");
    assert_eq!(message.body, "AUD-2024.mp3 · needs a name");
}

#[test]
fn several_downloads_are_counted() {
    let tracks = [
        track(1, Some("A"), Some("B"), "a.mp3"),
        needs_name("b.mp3"),
        track(3, None, None, "c.mp3"),
    ];
    let message = NotificationText::new_tracks(&tracks);
    assert_eq!(message.title, "New from Telegram");
    assert_eq!(message.body, "3 new tracks from Telegram");
}

#[test]
fn now_playing_names_the_title_and_artist() {
    let message =
        NotificationText::now_playing(&track(1, Some("Bahar"), Some("Homayoun"), "x.mp3"));
    assert_eq!(message.title, "Now playing");
    assert_eq!(message.body, "Bahar — Homayoun");
}

#[test]
fn now_playing_falls_back_to_the_file_name() {
    let message = NotificationText::now_playing(&track(1, None, None, "سلام.mp3"));
    assert_eq!(message.title, "Now playing");
    assert_eq!(message.body, "سلام.mp3");
}
