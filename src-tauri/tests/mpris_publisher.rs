use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use dropify_lib::desktop::{MprisMetadataMapper, MprisPublisher, MprisSignals, TrackLookup};
use dropify_lib::types::{
    AudioFormat, CoreEvent, NameSource, PlayerState, RepeatMode, Track, TrackId,
};
use mpris_server::{PlaybackStatus, Property, Time};

#[derive(Debug, Clone, PartialEq)]
enum Sent {
    Properties(Vec<Property>),
    Seeked(Time),
}

#[derive(Clone, Default)]
struct RecordingSignals(Arc<Mutex<Vec<Sent>>>);

impl RecordingSignals {
    fn sent(&self) -> Vec<Sent> {
        self.0.lock().unwrap().clone()
    }
}

impl MprisSignals for RecordingSignals {
    fn properties_changed(&self, properties: Vec<Property>) {
        self.0.lock().unwrap().push(Sent::Properties(properties));
    }

    fn seeked(&self, position: Time) {
        self.0.lock().unwrap().push(Sent::Seeked(position));
    }
}

#[derive(Clone, Default)]
struct SharedLookup(Arc<Mutex<HashMap<i64, Track>>>);

impl TrackLookup for SharedLookup {
    fn find(&self, id: TrackId) -> Option<Track> {
        self.0.lock().unwrap().get(&id.0).cloned()
    }
}

fn track(id: i64, title: &str) -> Track {
    Track {
        id: TrackId(id),
        rel_path: "a.mp3".into(),
        file_name: "a.mp3".into(),
        format: AudioFormat::Mp3,
        duration_ms: 60_000,
        title: Some(title.into()),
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

fn state(playing: bool, position_ms: u64) -> PlayerState {
    PlayerState {
        current: Some(TrackId(1)),
        playing,
        position_ms,
        duration_ms: 60_000,
        volume: 50,
        muted: false,
        shuffle: false,
        repeat: RepeatMode::Off,
        context_label: None,
    }
}

fn publisher(initial: Option<PlayerState>) -> (MprisPublisher, RecordingSignals, SharedLookup) {
    let signals = RecordingSignals::default();
    let lookup = SharedLookup::default();
    lookup.0.lock().unwrap().insert(1, track(1, "Song"));
    let publisher =
        MprisPublisher::new(Box::new(signals.clone()), Arc::new(lookup.clone()), initial);
    (publisher, signals, lookup)
}

#[test]
fn the_initial_state_is_remembered_but_not_sent() {
    let (mut publisher, signals, _) = publisher(Some(state(false, 0)));
    publisher.handle(CoreEvent::Player(state(false, 0)));
    assert!(signals.sent().is_empty());
}

#[test]
fn only_changed_properties_are_sent() {
    let (mut publisher, signals, _) = publisher(Some(state(false, 0)));
    publisher.handle(CoreEvent::Player(state(true, 0)));
    assert_eq!(
        signals.sent(),
        [Sent::Properties(vec![Property::PlaybackStatus(
            PlaybackStatus::Playing
        )])]
    );
}

#[test]
fn a_seek_is_signalled_after_its_property_changes() {
    let (mut publisher, signals, _) = publisher(Some(state(false, 0)));
    publisher.handle(CoreEvent::Player(state(true, 30_000)));
    assert_eq!(
        signals.sent(),
        [
            Sent::Properties(vec![Property::PlaybackStatus(PlaybackStatus::Playing)]),
            Sent::Seeked(Time::from_millis(30_000)),
        ]
    );
}

#[test]
fn positions_heard_while_playing_are_not_seeks() {
    let (mut publisher, signals, _) = publisher(Some(state(true, 0)));
    for position in [250, 500, 750, 1_000, 1_250, 1_500] {
        publisher.handle(CoreEvent::Position(position));
    }
    publisher.handle(CoreEvent::Player(state(false, 1_500)));
    assert_eq!(
        signals.sent(),
        [Sent::Properties(vec![Property::PlaybackStatus(
            PlaybackStatus::Paused
        )])]
    );
}

#[test]
fn an_edit_of_the_loaded_track_sends_its_new_metadata() {
    let (mut publisher, signals, lookup) = publisher(Some(state(true, 0)));
    let edited = track(1, "Better");
    lookup.0.lock().unwrap().insert(1, edited.clone());

    publisher.handle(CoreEvent::CurrentTrackEdited(TrackId(1)));

    assert_eq!(
        signals.sent(),
        [Sent::Properties(vec![Property::Metadata(
            MprisMetadataMapper::metadata(&edited)
        )])]
    );
}

#[test]
fn an_edit_of_another_track_sends_nothing() {
    let (mut publisher, signals, _) = publisher(Some(state(true, 0)));
    publisher.handle(CoreEvent::CurrentTrackEdited(TrackId(2)));
    assert!(signals.sent().is_empty());
}

#[test]
fn without_an_initial_state_the_first_state_sends_everything() {
    let (mut publisher, signals, _) = publisher(None);
    publisher.handle(CoreEvent::Player(state(true, 0)));
    let sent = signals.sent();
    assert_eq!(sent.len(), 1);
    let Sent::Properties(properties) = &sent[0] else {
        panic!("expected properties, got {sent:?}");
    };
    assert_eq!(properties.len(), 10);
}
