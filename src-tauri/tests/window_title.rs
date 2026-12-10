use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use dropify_lib::desktop::{CoreEventHub, TitleObserver, TitleTarget, TrackLookup, WindowTitle};
use dropify_lib::events::EventSink;
use dropify_lib::types::{
    AudioFormat, CoreEvent, LibraryChanged, NameSource, PlayerState, RepeatMode, Track, TrackId,
};
use serde_json::{json, Value};

fn track(id: i64, title: Option<&str>, artist: Option<&str>) -> Track {
    Track {
        id: TrackId(id),
        rel_path: "Sub/raw name.mp3".into(),
        file_name: "raw name.mp3".into(),
        format: AudioFormat::Mp3,
        duration_ms: 1_000,
        title: title.map(str::to_owned),
        title_source: NameSource::Tags,
        artist: artist.map(str::to_owned),
        artist_source: NameSource::Tags,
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

#[test]
fn playing_shows_title_artist_and_app() {
    let track = track(1, Some("Song"), Some("Singer"));
    assert_eq!(
        WindowTitle::format(Some(&track), true),
        "Song — Singer · Dropify"
    );
}

#[test]
fn playing_without_artist_shows_title_and_app() {
    let track = track(1, Some("Song"), None);
    assert_eq!(WindowTitle::format(Some(&track), true), "Song · Dropify");
}

#[test]
fn playing_without_title_shows_the_file_name() {
    let track = track(1, None, None);
    assert_eq!(
        WindowTitle::format(Some(&track), true),
        "raw name.mp3 · Dropify"
    );
}

#[test]
fn paused_stopped_or_empty_shows_the_app_name() {
    let track = track(1, Some("Song"), Some("Singer"));
    assert_eq!(WindowTitle::format(Some(&track), false), "Dropify");
    assert_eq!(WindowTitle::format(None, true), "Dropify");
    assert_eq!(WindowTitle::format(None, false), "Dropify");
}

struct FakeLookup(HashMap<i64, Track>);

impl TrackLookup for FakeLookup {
    fn find(&self, id: TrackId) -> Option<Track> {
        self.0.get(&id.0).cloned()
    }
}

#[derive(Default)]
struct RecordingTarget {
    titles: Mutex<Vec<String>>,
    arrived: Condvar,
}

impl RecordingTarget {
    fn wait_for_count(&self, count: usize) -> Vec<String> {
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut titles = self.titles.lock().unwrap();
        while titles.len() < count {
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "timed out: {titles:?}");
            titles = self.arrived.wait_timeout(titles, left).unwrap().0;
        }
        titles.clone()
    }
}

impl TitleTarget for RecordingTarget {
    fn set_title(&self, title: &str) -> Result<(), String> {
        self.titles.lock().unwrap().push(title.to_owned());
        self.arrived.notify_all();
        Ok(())
    }
}

#[derive(Default)]
struct ForwardedSink(Mutex<Vec<String>>);

impl EventSink for ForwardedSink {
    fn send(&self, name: &str, _payload: Value) -> Result<(), String> {
        self.0.lock().unwrap().push(name.to_owned());
        Ok(())
    }
}

fn state(current: Option<i64>, playing: bool) -> Value {
    serde_json::to_value(PlayerState {
        current: current.map(TrackId),
        playing,
        position_ms: 0,
        duration_ms: 0,
        volume: 50,
        muted: false,
        shuffle: false,
        repeat: RepeatMode::Off,
        context_label: None,
    })
    .unwrap()
}

/// A hub feeding a title observer, the way the app wires them.
struct Wired {
    hub: CoreEventHub,
    observer: Arc<TitleObserver>,
    target: Arc<RecordingTarget>,
    inner: Arc<ForwardedSink>,
}

fn wired(tracks: Option<Arc<dyn TrackLookup>>) -> Wired {
    let target = Arc::new(RecordingTarget::default());
    let inner = Arc::new(ForwardedSink::default());
    let observer = Arc::new(TitleObserver::new(target.clone()));
    if let Some(tracks) = tracks {
        observer.bind(tracks);
    }
    let hub = CoreEventHub::new(inner.clone());
    hub.register("test-window-title", observer.clone());
    Wired {
        hub,
        observer,
        target,
        inner,
    }
}

fn bound_observer() -> (
    CoreEventHub,
    Arc<TitleObserver>,
    Arc<RecordingTarget>,
    Arc<ForwardedSink>,
) {
    let tracks = HashMap::from([(1, track(1, Some("Song"), Some("Singer")))]);
    let wired = wired(Some(Arc::new(FakeLookup(tracks))));
    (wired.hub, wired.observer, wired.target, wired.inner)
}

#[test]
fn player_state_events_set_the_title_and_still_reach_the_ui() {
    let (hub, _observer, target, inner) = bound_observer();

    hub.send("player:state", state(Some(1), true)).unwrap();
    hub.send("player:state", state(Some(1), false)).unwrap();

    assert_eq!(
        target.wait_for_count(2),
        ["Song — Singer · Dropify", "Dropify"]
    );
    assert_eq!(*inner.0.lock().unwrap(), ["player:state", "player:state"]);
}

#[test]
fn other_events_and_unknown_tracks_leave_the_app_name() {
    let (hub, _observer, target, inner) = bound_observer();

    hub.send("player:position", json!({ "position_ms": 5 }))
        .unwrap();
    hub.send("player:state", state(Some(99), true)).unwrap();

    assert_eq!(target.wait_for_count(1), ["Dropify"]);
    assert_eq!(
        *inner.0.lock().unwrap(),
        ["player:position", "player:state"]
    );
}

#[test]
fn events_before_binding_are_forwarded_without_a_title() {
    let wired = wired(None);

    wired
        .hub
        .send("player:state", state(Some(1), true))
        .unwrap();
    wired.hub.publish(CoreEvent::WindowCreated);

    assert_eq!(*wired.inner.0.lock().unwrap(), ["player:state"]);
    assert!(wired.target.titles.lock().unwrap().is_empty());
}

#[derive(Clone, Default)]
struct SharedLookup(Arc<Mutex<HashMap<i64, Track>>>);

impl TrackLookup for SharedLookup {
    fn find(&self, id: TrackId) -> Option<Track> {
        self.0.lock().unwrap().get(&id.0).cloned()
    }
}

fn library_changed(tracks: Vec<Track>) -> Value {
    serde_json::to_value(LibraryChanged::all(tracks)).unwrap()
}

#[test]
fn a_library_change_of_the_playing_track_refreshes_the_title() {
    let lookup = SharedLookup::default();
    lookup
        .0
        .lock()
        .unwrap()
        .insert(1, track(1, Some("Song"), Some("Singer")));
    let Wired { hub, target, .. } = wired(Some(Arc::new(lookup.clone())));
    hub.send("player:state", state(Some(1), true)).unwrap();
    target.wait_for_count(1);

    let edited = track(1, Some("Better"), Some("Singer"));
    lookup.0.lock().unwrap().insert(1, edited.clone());
    hub.send("library:changed", library_changed(vec![edited]))
        .unwrap();

    assert_eq!(
        target.wait_for_count(2),
        ["Song — Singer · Dropify", "Better — Singer · Dropify"]
    );
}

#[test]
fn a_library_change_of_another_track_leaves_the_title_alone() {
    let lookup = SharedLookup::default();
    lookup
        .0
        .lock()
        .unwrap()
        .insert(1, track(1, Some("Song"), Some("Singer")));
    let Wired { hub, target, .. } = wired(Some(Arc::new(lookup)));
    hub.send("player:state", state(Some(1), true)).unwrap();
    target.wait_for_count(1);

    hub.send(
        "library:changed",
        library_changed(vec![track(2, Some("Other"), None)]),
    )
    .unwrap();
    hub.send("player:state", state(Some(1), false)).unwrap();

    assert_eq!(
        target.wait_for_count(2),
        ["Song — Singer · Dropify", "Dropify"]
    );
}

#[test]
fn a_new_window_shows_the_last_title_again() {
    let (hub, _observer, target, _inner) = bound_observer();
    hub.send("player:state", state(Some(1), true)).unwrap();
    target.wait_for_count(1);

    hub.publish(CoreEvent::WindowCreated);

    assert_eq!(
        target.wait_for_count(2),
        ["Song — Singer · Dropify", "Song — Singer · Dropify"]
    );
}

#[test]
fn a_new_window_before_any_player_state_sets_nothing() {
    let (hub, _observer, target, _inner) = bound_observer();

    hub.publish(CoreEvent::WindowCreated);
    hub.send("player:state", state(Some(1), false)).unwrap();

    assert_eq!(target.wait_for_count(1), ["Dropify"]);
}
