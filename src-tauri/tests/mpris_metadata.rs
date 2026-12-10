use dropify_lib::desktop::MprisMetadataMapper;
use dropify_lib::types::{AudioFormat, NameSource, RepeatMode, Track, TrackId};
use mpris_server::{LoopStatus, Time};

fn track(cover_path: Option<&str>) -> Track {
    Track {
        id: TrackId(42),
        rel_path: "Sub/raw name.mp3".into(),
        file_name: "raw name.mp3".into(),
        format: AudioFormat::Mp3,
        duration_ms: 215_500,
        title: Some("Song".into()),
        title_source: NameSource::Tags,
        artist: Some("Singer".into()),
        artist_source: NameSource::Tags,
        album: Some("Album".into()),
        cover_path: cover_path.map(str::to_owned),
        first_seen_at: 0,
        is_new: false,
        needs_tags: false,
        liked: false,
        liked_at: None,
        play_count: 0,
        last_error: None,
    }
}

#[test]
fn metadata_has_the_track_keys() {
    let metadata = MprisMetadataMapper::metadata(&track(None));
    assert_eq!(
        metadata.trackid().map(|id| id.as_str().to_owned()),
        Some("/app/dropify/track/42".to_owned())
    );
    assert_eq!(metadata.title(), Some("Song"));
    assert_eq!(metadata.artist(), Some(vec!["Singer".to_owned()]));
    assert_eq!(metadata.album(), Some("Album"));
    assert_eq!(metadata.art_url(), None);
}

#[test]
fn length_is_in_microseconds() {
    let metadata = MprisMetadataMapper::metadata(&track(None));
    assert_eq!(metadata.length().map(|t| t.as_micros()), Some(215_500_000));
}

#[test]
fn missing_title_falls_back_to_the_file_name_and_missing_artist_is_left_out() {
    let mut untagged = track(None);
    untagged.title = None;
    untagged.artist = None;
    untagged.album = None;
    let metadata = MprisMetadataMapper::metadata(&untagged);
    assert_eq!(metadata.title(), Some("raw name.mp3"));
    assert_eq!(metadata.artist(), None);
    assert_eq!(metadata.album(), None);
}

#[test]
fn art_url_is_a_percent_encoded_file_url_for_persian_paths() {
    let metadata =
        MprisMetadataMapper::metadata(&track(Some("/home/u/.cache/dropify/covers/آهنگ من.jpg")));
    assert_eq!(
        metadata.art_url().as_deref(),
        Some("file:///home/u/.cache/dropify/covers/%D8%A2%D9%87%D9%86%DA%AF%20%D9%85%D9%86.jpg")
    );
}

#[test]
fn track_ids_are_valid_object_paths() {
    for id in [0, 1, 42, i64::MAX] {
        let path = MprisMetadataMapper::track_id(TrackId(id));
        assert_eq!(path.as_str(), format!("/app/dropify/track/{id}"));
    }
    assert_eq!(
        MprisMetadataMapper::external_track_id().as_str(),
        "/app/dropify/track/external"
    );
}

#[test]
fn minimal_metadata_has_only_the_id_and_the_length() {
    let metadata =
        MprisMetadataMapper::minimal_metadata(MprisMetadataMapper::external_track_id(), 3_000);
    assert_eq!(
        metadata.trackid().map(|id| id.as_str().to_owned()),
        Some("/app/dropify/track/external".to_owned())
    );
    assert_eq!(metadata.length(), Some(Time::from_millis(3_000)));
    assert_eq!(metadata.title(), None);
}

#[test]
fn repeat_mode_and_loop_status_round_trip() {
    let pairs = [
        (RepeatMode::Off, LoopStatus::None),
        (RepeatMode::All, LoopStatus::Playlist),
        (RepeatMode::One, LoopStatus::Track),
    ];
    for (repeat, status) in pairs {
        assert_eq!(MprisMetadataMapper::loop_status(repeat), status);
        assert_eq!(MprisMetadataMapper::repeat_mode(status), repeat);
    }
}

#[test]
fn volume_maps_to_a_fraction_and_back() {
    for level in [0_u8, 1, 37, 50, 99, 100] {
        let volume = MprisMetadataMapper::volume(level, false);
        assert_eq!(MprisMetadataMapper::volume_level(volume), level);
    }
    assert_eq!(MprisMetadataMapper::volume(50, false), 0.5);
}

#[test]
fn muted_volume_reads_as_zero() {
    assert_eq!(MprisMetadataMapper::volume(80, true), 0.0);
}

#[test]
fn volume_out_of_range_is_clamped() {
    assert_eq!(MprisMetadataMapper::volume_level(1.7), 100);
    assert_eq!(MprisMetadataMapper::volume_level(-0.3), 0);
    assert_eq!(MprisMetadataMapper::volume_level(f64::NAN), 0);
}

#[test]
fn position_maps_between_milliseconds_and_microseconds() {
    assert_eq!(MprisMetadataMapper::time(1_234).as_micros(), 1_234_000);
    assert_eq!(
        MprisMetadataMapper::millis(Time::from_micros(5_678_900)),
        5_678
    );
    assert_eq!(MprisMetadataMapper::millis(Time::from_micros(-10)), 0);
}
