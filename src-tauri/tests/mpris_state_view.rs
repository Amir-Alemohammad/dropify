use std::mem::discriminant;

use dropify_lib::desktop::{MprisMetadataMapper, MprisPropertyCache, MprisStateView};
use dropify_lib::types::{AudioFormat, NameSource, PlayerState, RepeatMode, Track, TrackId};
use mpris_server::{LoopStatus, Metadata, PlaybackStatus, Property, TrackId as MprisTrackId};

fn track() -> Track {
    Track {
        id: TrackId(7),
        rel_path: "a.mp3".into(),
        file_name: "a.mp3".into(),
        format: AudioFormat::Mp3,
        duration_ms: 60_000,
        title: Some("Song".into()),
        title_source: NameSource::Tags,
        artist: None,
        artist_source: NameSource::FileName,
        album: None,
        cover_path: None,
        first_seen_at: 0,
        is_new: false,
        needs_tags: false,
        liked: false,
        liked_at: None,
        play_count: 0,
        last_error: None,
    }
}

fn state(current: Option<i64>, playing: bool, duration_ms: u64) -> PlayerState {
    PlayerState {
        current: current.map(TrackId),
        playing,
        position_ms: 0,
        duration_ms,
        volume: 50,
        muted: false,
        shuffle: true,
        repeat: RepeatMode::All,
        context_label: None,
    }
}

fn find(properties: &[Property], wanted: &Property) -> Property {
    properties
        .iter()
        .find(|p| discriminant(*p) == discriminant(wanted))
        .cloned()
        .expect("property present")
}

#[test]
fn playback_status_follows_the_player() {
    assert_eq!(
        MprisStateView::playback_status(&state(Some(7), true, 60_000)),
        PlaybackStatus::Playing
    );
    assert_eq!(
        MprisStateView::playback_status(&state(Some(7), false, 60_000)),
        PlaybackStatus::Paused
    );
    assert_eq!(
        MprisStateView::playback_status(&state(None, false, 0)),
        PlaybackStatus::Stopped
    );
}

#[test]
fn an_outside_file_counts_as_loaded() {
    let outside = state(None, true, 5_000);
    assert!(MprisStateView::loaded(&outside));
    assert_eq!(
        MprisStateView::track_id(&outside),
        MprisMetadataMapper::external_track_id()
    );
    assert!(!MprisStateView::loaded(&state(None, false, 0)));
    assert_eq!(
        MprisStateView::track_id(&state(None, false, 0)),
        MprisTrackId::NO_TRACK
    );
}

#[test]
fn metadata_uses_the_library_track_when_found() {
    let metadata = MprisStateView::metadata(&state(Some(7), true, 60_000), Some(&track()));
    assert_eq!(metadata.title(), Some("Song"));
}

#[test]
fn metadata_of_a_track_not_found_keeps_its_id_and_length() {
    let metadata = MprisStateView::metadata(&state(Some(9), true, 4_000), None);
    assert_eq!(
        metadata.trackid(),
        Some(MprisMetadataMapper::track_id(TrackId(9)))
    );
    assert_eq!(metadata.length(), Some(MprisMetadataMapper::time(4_000)));
}

#[test]
fn metadata_with_nothing_loaded_is_empty() {
    let metadata = MprisStateView::metadata(&state(None, false, 0), None);
    assert_eq!(metadata.trackid(), None);
}

#[test]
fn properties_describe_the_state() {
    let properties = MprisStateView::properties(&state(Some(7), true, 60_000), Some(&track()));
    assert_eq!(
        find(
            &properties,
            &Property::PlaybackStatus(PlaybackStatus::Stopped)
        ),
        Property::PlaybackStatus(PlaybackStatus::Playing)
    );
    assert_eq!(
        find(&properties, &Property::LoopStatus(LoopStatus::None)),
        Property::LoopStatus(LoopStatus::Playlist)
    );
    assert_eq!(
        find(&properties, &Property::Shuffle(false)),
        Property::Shuffle(true)
    );
    assert_eq!(
        find(&properties, &Property::Volume(0.0)),
        Property::Volume(0.5)
    );
    assert_eq!(
        find(&properties, &Property::Metadata(Metadata::new())),
        Property::Metadata(MprisMetadataMapper::metadata(&track()))
    );
    for can in [
        Property::CanPlay(false),
        Property::CanPause(false),
        Property::CanSeek(false),
        Property::CanGoNext(false),
        Property::CanGoPrevious(false),
    ] {
        assert_ne!(
            find(&properties, &can),
            can,
            "{can:?} should be true with a track loaded"
        );
    }
}

#[test]
fn controls_are_off_with_nothing_loaded() {
    let properties = MprisStateView::properties(&state(None, false, 0), None);
    for can in [
        Property::CanPlay(false),
        Property::CanPause(false),
        Property::CanSeek(false),
        Property::CanGoNext(false),
        Property::CanGoPrevious(false),
    ] {
        assert_eq!(find(&properties, &can), can);
    }
}

#[test]
fn the_cache_reports_only_what_changed() {
    let mut cache = MprisPropertyCache::new();
    let first = MprisStateView::properties(&state(Some(7), false, 60_000), Some(&track()));
    assert_eq!(cache.changes(first.clone()).len(), first.len());
    assert!(cache.changes(first).is_empty());
    let playing = MprisStateView::properties(&state(Some(7), true, 60_000), Some(&track()));
    assert_eq!(
        cache.changes(playing),
        vec![Property::PlaybackStatus(PlaybackStatus::Playing)]
    );
}
