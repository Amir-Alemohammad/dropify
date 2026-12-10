use std::panic;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use dropify_lib::desktop::{CoreEventHub, CoreObserver};
use dropify_lib::events::EventSink;
use dropify_lib::types::{
    AudioFormat, CoreEvent, LibraryChanged, NameSource, PlayerState, RepeatMode, Track, TrackId,
};
use serde_json::{json, Value};

#[derive(Default)]
struct RecordingObserver {
    events: Mutex<Vec<CoreEvent>>,
    arrived: Condvar,
}

impl RecordingObserver {
    fn wait_for_count(&self, count: usize) -> Vec<CoreEvent> {
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut events = self.events.lock().unwrap();
        while events.len() < count {
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "timed out: {events:?}");
            events = self.arrived.wait_timeout(events, left).unwrap().0;
        }
        events.clone()
    }
}

impl CoreObserver for RecordingObserver {
    fn observe(&self, event: CoreEvent) {
        self.events.lock().unwrap().push(event);
        self.arrived.notify_all();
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

fn player_state(current: Option<i64>) -> PlayerState {
    PlayerState {
        current: current.map(TrackId),
        playing: true,
        position_ms: 0,
        duration_ms: 60_000,
        volume: 50,
        muted: false,
        shuffle: false,
        repeat: RepeatMode::Off,
        context_label: None,
    }
}

fn track(id: i64) -> Track {
    Track {
        id: TrackId(id),
        rel_path: "a.mp3".into(),
        file_name: "a.mp3".into(),
        format: AudioFormat::Mp3,
        duration_ms: 60_000,
        title: None,
        title_source: NameSource::FileName,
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

fn library_changed(ids: &[i64]) -> Value {
    serde_json::to_value(LibraryChanged::all(
        ids.iter().map(|id| track(*id)).collect(),
    ))
    .unwrap()
}

fn hub_with(observers: &[Arc<dyn CoreObserver>]) -> (CoreEventHub, Arc<ForwardedSink>) {
    let inner = Arc::new(ForwardedSink::default());
    let hub = CoreEventHub::new(inner.clone());
    for (index, observer) in observers.iter().enumerate() {
        hub.register(&format!("test-observer-{index}"), observer.clone());
    }
    (hub, inner)
}

#[test]
fn each_event_is_read_once_and_reaches_every_observer() {
    let first = Arc::new(RecordingObserver::default());
    let second = Arc::new(RecordingObserver::default());
    let (hub, inner) = hub_with(&[first.clone(), second.clone()]);

    hub.send(
        "player:state",
        serde_json::to_value(player_state(Some(1))).unwrap(),
    )
    .unwrap();
    hub.send("player:position", json!({ "position_ms": 250 }))
        .unwrap();
    hub.send("library:changed", library_changed(&[2])).unwrap();
    hub.send("library:changed", library_changed(&[1, 2]))
        .unwrap();
    hub.send("settings:changed", json!({})).unwrap();

    let expected = vec![
        CoreEvent::Player(player_state(Some(1))),
        CoreEvent::Position(250),
        CoreEvent::CurrentTrackEdited(TrackId(1)),
    ];
    assert_eq!(first.wait_for_count(3), expected);
    assert_eq!(second.wait_for_count(3), expected);
    assert_eq!(
        *inner.0.lock().unwrap(),
        [
            "player:state",
            "player:position",
            "library:changed",
            "library:changed",
            "settings:changed"
        ]
    );
}

#[test]
fn a_library_change_with_no_track_loaded_is_not_read() {
    let observer = Arc::new(RecordingObserver::default());
    let shared: Arc<dyn CoreObserver> = observer.clone();
    let (hub, _inner) = hub_with(&[shared]);

    hub.send(
        "player:state",
        serde_json::to_value(player_state(None)).unwrap(),
    )
    .unwrap();
    hub.send("library:changed", library_changed(&[1])).unwrap();
    hub.send("player:position", json!({ "position_ms": 1 }))
        .unwrap();

    assert_eq!(
        observer.wait_for_count(2),
        [
            CoreEvent::Player(player_state(None)),
            CoreEvent::Position(1)
        ]
    );
}

#[test]
fn events_reach_the_ui_with_no_observer() {
    let (hub, inner) = hub_with(&[]);
    hub.send("player:state", json!("not a state")).unwrap();
    assert_eq!(*inner.0.lock().unwrap(), ["player:state"]);
}

struct SlowObserver;

impl CoreObserver for SlowObserver {
    fn observe(&self, _event: CoreEvent) {
        thread::sleep(Duration::from_millis(300));
    }
}

#[test]
fn a_slow_observer_does_not_hold_up_the_emitter_or_the_others() {
    let fast = Arc::new(RecordingObserver::default());
    let (hub, _inner) = hub_with(&[Arc::new(SlowObserver), fast.clone()]);

    let started = Instant::now();
    for position in 0..5 {
        hub.send("player:position", json!({ "position_ms": position }))
            .unwrap();
    }

    assert!(started.elapsed() < Duration::from_millis(200));
    assert_eq!(fast.wait_for_count(5).len(), 5);
}

/// Sets its flag while unwinding, after the panic hook has run.
struct UnwindFlag(Arc<AtomicBool>);

impl Drop for UnwindFlag {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

struct PanickingObserver(Arc<AtomicBool>);

impl CoreObserver for PanickingObserver {
    fn observe(&self, _event: CoreEvent) {
        let _flag = UnwindFlag(self.0.clone());
        panic!("observer failed");
    }
}

#[test]
fn a_panicking_observer_does_not_stop_the_emitter_or_the_others() {
    let unwound = Arc::new(AtomicBool::new(false));
    let others = Arc::new(RecordingObserver::default());
    let quiet_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let (hub, inner) = hub_with(&[Arc::new(PanickingObserver(unwound.clone())), others.clone()]);

    hub.send("player:position", json!({ "position_ms": 1 }))
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !unwound.load(Ordering::SeqCst) {
        assert!(Instant::now() < deadline, "the observer never panicked");
        thread::sleep(Duration::from_millis(5));
    }
    thread::sleep(Duration::from_millis(50));
    panic::set_hook(quiet_hook);
    hub.send("player:position", json!({ "position_ms": 2 }))
        .unwrap();

    assert_eq!(
        others.wait_for_count(2),
        [CoreEvent::Position(1), CoreEvent::Position(2)]
    );
    assert_eq!(inner.0.lock().unwrap().len(), 2);
}

struct RefusingObserver(Arc<AtomicBool>);

impl CoreObserver for RefusingObserver {
    fn start(&self) -> bool {
        false
    }

    fn observe(&self, _event: CoreEvent) {
        self.0.store(true, Ordering::SeqCst);
    }
}

#[test]
fn an_observer_that_does_not_start_gets_nothing() {
    let observed = Arc::new(AtomicBool::new(false));
    let others = Arc::new(RecordingObserver::default());
    let (hub, _inner) = hub_with(&[Arc::new(RefusingObserver(observed.clone())), others.clone()]);

    hub.send("player:position", json!({ "position_ms": 1 }))
        .unwrap();
    hub.send("player:position", json!({ "position_ms": 2 }))
        .unwrap();

    assert_eq!(others.wait_for_count(2).len(), 2);
    assert!(!observed.load(Ordering::SeqCst));
}
