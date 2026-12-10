use dropify_lib::library::{TrackMapper, TrackRow};
use dropify_lib::metadata::CoverCache;
use dropify_lib::types::{AudioFormat, NameSource, TrackId};

/// A moment shortly after the default row was first seen.
const NOW: i64 = 2_000;

fn row() -> TrackRow {
    TrackRow {
        id: TrackId(7),
        rel_path: "Sub/Artist - Song.mp3".into(),
        size: 1,
        file_modified_at: 0,
        fingerprint: "fp".into(),
        format: AudioFormat::Mp3,
        duration_ms: 4_000,
        bitrate: None,
        tag_title: None,
        tag_artist: None,
        tag_album: None,
        has_cover: false,
        guessed_title: None,
        guessed_artist: None,
        override_title: None,
        override_artist: None,
        first_seen_at: 1_000,
        missing_since: None,
        last_error: None,
        play_count: 0,
        has_play: false,
        liked_at: None,
    }
}

fn covers() -> CoverCache {
    CoverCache::new(std::path::Path::new("/nonexistent-cache"))
}

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

fn fully_named() -> TrackRow {
    TrackRow {
        override_title: some("O title"),
        override_artist: some("O artist"),
        tag_title: some("T title"),
        tag_artist: some("T artist"),
        guessed_title: some("G title"),
        guessed_artist: some("G artist"),
        ..row()
    }
}

#[test]
fn override_wins_over_tags_guess_and_file_name() {
    let track = TrackMapper::to_track(&fully_named(), None, NOW, &covers());
    assert_eq!(track.title.as_deref(), Some("O title"));
    assert_eq!(track.title_source, NameSource::Override);
    assert_eq!(track.artist.as_deref(), Some("O artist"));
    assert_eq!(track.artist_source, NameSource::Override);
    assert!(!track.needs_tags);
}

#[test]
fn tags_win_over_guess_when_no_override() {
    let r = TrackRow {
        override_title: None,
        override_artist: None,
        ..fully_named()
    };
    let track = TrackMapper::to_track(&r, None, NOW, &covers());
    assert_eq!(track.title.as_deref(), Some("T title"));
    assert_eq!(track.title_source, NameSource::Tags);
    assert_eq!(track.artist.as_deref(), Some("T artist"));
    assert_eq!(track.artist_source, NameSource::Tags);
}

#[test]
fn guess_wins_over_file_name_when_no_tags() {
    let r = TrackRow {
        tag_title: None,
        tag_artist: None,
        override_title: None,
        override_artist: None,
        ..fully_named()
    };
    let track = TrackMapper::to_track(&r, None, NOW, &covers());
    assert_eq!(track.title.as_deref(), Some("G title"));
    assert_eq!(track.title_source, NameSource::Guess);
    assert_eq!(track.artist.as_deref(), Some("G artist"));
    assert_eq!(track.artist_source, NameSource::Guess);
    assert!(!track.needs_tags);
}

#[test]
fn file_name_stem_is_the_last_title_fallback() {
    let track = TrackMapper::to_track(&row(), None, NOW, &covers());
    assert_eq!(track.file_name, "Artist - Song.mp3");
    assert_eq!(track.title.as_deref(), Some("Artist - Song"));
    assert_eq!(track.title_source, NameSource::FileName);
}

#[test]
fn artist_has_no_file_name_fallback() {
    let track = TrackMapper::to_track(&row(), None, NOW, &covers());
    assert_eq!(track.artist, None);
    assert_eq!(track.artist_source, NameSource::FileName);
}

#[test]
fn empty_and_whitespace_fields_fall_through() {
    let r = TrackRow {
        override_title: some(""),
        override_artist: some("   "),
        tag_title: some("\t"),
        tag_artist: some(""),
        guessed_title: some("G title"),
        guessed_artist: some("G artist"),
        ..row()
    };
    let track = TrackMapper::to_track(&r, None, NOW, &covers());
    assert_eq!(track.title.as_deref(), Some("G title"));
    assert_eq!(track.title_source, NameSource::Guess);
    assert_eq!(track.artist.as_deref(), Some("G artist"));
    assert_eq!(track.artist_source, NameSource::Guess);
}

#[test]
fn values_are_trimmed() {
    let r = TrackRow {
        tag_title: some("  Padded  "),
        ..row()
    };
    assert_eq!(
        TrackMapper::to_track(&r, None, NOW, &covers())
            .title
            .as_deref(),
        Some("Padded")
    );
}

#[test]
fn needs_tags_when_title_only_comes_from_the_file_name() {
    let r = TrackRow {
        tag_artist: some("Someone"),
        ..row()
    };
    let track = TrackMapper::to_track(&r, None, NOW, &covers());
    assert_eq!(track.title_source, NameSource::FileName);
    assert!(track.needs_tags);
}

#[test]
fn needs_tags_when_artist_is_missing() {
    let r = TrackRow {
        tag_title: some("Song"),
        ..row()
    };
    assert!(TrackMapper::to_track(&r, None, NOW, &covers()).needs_tags);
}

#[test]
fn override_clears_needs_tags() {
    let r = TrackRow {
        override_title: some("Song"),
        override_artist: some("Someone"),
        ..row()
    };
    assert!(!TrackMapper::to_track(&r, None, NOW, &covers()).needs_tags);
}

#[test]
fn is_new_only_when_first_seen_after_previous_scan() {
    let r = row(); // first_seen_at = 1_000
    assert!(TrackMapper::to_track(&r, Some(999), NOW, &covers()).is_new);
    assert!(!TrackMapper::to_track(&r, Some(1_000), NOW, &covers()).is_new);
    assert!(!TrackMapper::to_track(&r, Some(1_500), NOW, &covers()).is_new);
}

#[test]
fn nothing_is_new_before_the_first_ever_scan() {
    assert!(!TrackMapper::to_track(&row(), None, NOW, &covers()).is_new);
}

#[test]
fn copies_file_fields_and_uses_placeholders_for_later_specs() {
    let r = TrackRow {
        tag_album: some("Album"),
        ..row()
    };
    let track = TrackMapper::to_track(&r, None, NOW, &covers());
    assert_eq!(track.id, TrackId(7));
    assert_eq!(track.rel_path, "Sub/Artist - Song.mp3");
    assert_eq!(track.format, AudioFormat::Mp3);
    assert_eq!(track.duration_ms, 4_000);
    assert_eq!(track.album.as_deref(), Some("Album"));
    assert_eq!(track.first_seen_at, 1_000);
    assert!(!track.liked);
    assert_eq!(track.liked_at, None);
    assert_eq!(track.play_count, 0);
    assert_eq!(track.cover_path, None);
    assert_eq!(track.last_error, None);
}

#[test]
fn copies_the_play_count_and_the_last_error() {
    let r = TrackRow {
        play_count: 4,
        last_error: some("the file is damaged"),
        ..row()
    };
    let track = TrackMapper::to_track(&r, None, NOW, &covers());
    assert_eq!(track.play_count, 4);
    assert_eq!(track.last_error.as_deref(), Some("the file is damaged"));
}

#[test]
fn display_title_follows_the_name_rule() {
    assert_eq!(TrackMapper::display_title(&fully_named()), "O title");
    assert_eq!(TrackMapper::display_title(&row()), "Artist - Song");
}

#[test]
fn cover_path_needs_both_the_flag_and_the_cached_file() {
    let dir = tempfile::TempDir::new().unwrap();
    let cache = CoverCache::new(dir.path());
    let cover_path = |has_cover: bool| {
        let r = TrackRow {
            has_cover,
            fingerprint: "abc-123".into(),
            ..row()
        };
        TrackMapper::to_track(&r, None, NOW, &cache).cover_path
    };
    assert_eq!(cover_path(true), None, "flag set, no file");
    assert_eq!(cover_path(false), None, "no flag, no file");
    let file = cache.path_for("abc-123");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, b"jpg").unwrap();
    assert_eq!(cover_path(true), Some(file.to_string_lossy().into_owned()));
    assert_eq!(cover_path(false), None, "file but no flag");
}

#[test]
fn unsafe_fingerprint_gives_no_cover_path() {
    let dir = tempfile::TempDir::new().unwrap();
    let r = TrackRow {
        has_cover: true,
        fingerprint: "../x".into(),
        ..row()
    };
    let track = TrackMapper::to_track(&r, None, NOW, &CoverCache::new(dir.path()));
    assert_eq!(track.cover_path, None);
}

#[test]
fn a_like_time_marks_the_track_liked() {
    let r = TrackRow {
        liked_at: Some(1_234),
        ..row()
    };
    let track = TrackMapper::to_track(&r, None, NOW, &covers());
    assert!(track.liked);
    assert_eq!(track.liked_at, Some(1_234));
}

#[test]
fn a_track_with_any_play_is_not_new() {
    let r = TrackRow {
        has_play: true,
        play_count: 0,
        ..row()
    };
    assert!(!TrackMapper::to_track(&r, Some(999), NOW, &covers()).is_new);
}

#[test]
fn a_track_is_new_for_seven_days_only() {
    let week = 7 * 86_400;
    let r = row();
    assert!(TrackMapper::to_track(&r, Some(999), r.first_seen_at + week - 1, &covers()).is_new);
    assert!(!TrackMapper::to_track(&r, Some(999), r.first_seen_at + week, &covers()).is_new);
}
