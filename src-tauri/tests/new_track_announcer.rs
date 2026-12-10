mod common;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use common::fake_clock::FakeClock;
use common::recording_sink::RecordingSink;
use dropify_lib::constants::events::LIBRARY_NEW_TRACKS;
use dropify_lib::db::Database;
use dropify_lib::events::EventEmitter;
use dropify_lib::library::{TickClock, TrackCatalog, TrackRepository};
use dropify_lib::metadata::CoverCache;
use dropify_lib::paths::AppPaths;
use dropify_lib::settings::SettingsStore;
use dropify_lib::types::{
    AudioFormat, FileEntry, NewTracks, Settings, Track, TrackId, TrackMetadata,
};
use dropify_lib::watcher::{NewTrackAnnouncer, NewTrackNotifier, NewTracksSink, WindowFocus};
use tempfile::TempDir;

const NOW: i64 = 1_700_000_000;
const WINDOW_MS: u64 = 10_000;

struct FakeTicks(AtomicU64);

impl FakeTicks {
    fn advance(&self, ms: u64) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }
}

impl TickClock for FakeTicks {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

struct FakeFocus(bool);

impl WindowFocus for FakeFocus {
    fn is_focused(&self) -> bool {
        self.0
    }
}

#[derive(Default)]
struct RecordingNotifier(Mutex<Vec<Vec<TrackId>>>);

impl NewTrackNotifier for RecordingNotifier {
    fn notify(&self, tracks: &[Track]) {
        self.0
            .lock()
            .unwrap()
            .push(tracks.iter().map(|track| track.id).collect());
    }
}

struct Harness {
    _home: TempDir,
    db: Arc<Database>,
    sink: Arc<RecordingSink>,
    ticks: Arc<FakeTicks>,
    notifier: Arc<RecordingNotifier>,
    announcer: NewTrackAnnouncer,
}

impl Harness {
    fn new(notify_enabled: bool, focused: bool) -> Self {
        let home = TempDir::new().unwrap();
        let paths = AppPaths::with_root(home.path());
        paths.ensure_dirs().unwrap();
        let settings = Arc::new(SettingsStore::load(&paths));
        let current = settings.get();
        settings
            .update(Settings {
                notify_new_downloads: notify_enabled,
                ..current
            })
            .unwrap();
        let db = Arc::new(Database::open_in_memory().unwrap());
        let covers = Arc::new(CoverCache::new(&paths.cache_dir().join("covers")));
        let catalog = Arc::new(TrackCatalog::new(
            db.clone(),
            covers,
            Arc::new(FakeClock::new(NOW)),
        ));
        let sink = Arc::new(RecordingSink::default());
        let ticks = Arc::new(FakeTicks(AtomicU64::new(0)));
        let focus = Arc::new(FakeFocus(focused));
        let notifier = Arc::new(RecordingNotifier::default());
        let announcer = NewTrackAnnouncer::new(
            catalog,
            EventEmitter::new(sink.clone()),
            settings,
            notifier.clone(),
            focus,
            ticks.clone(),
        );
        Self {
            _home: home,
            db,
            sink,
            ticks,
            notifier,
            announcer,
        }
    }

    fn add(&self, name: &str) -> TrackId {
        let entry = FileEntry {
            rel_path: name.to_owned(),
            abs_path: PathBuf::from(name),
            size: 1,
            modified_at: 0,
            format: AudioFormat::Mp3,
        };
        let meta = TrackMetadata {
            title: Some(name.to_owned()),
            artist: None,
            album: None,
            duration_ms: 1_000,
            bitrate: None,
            has_cover: false,
            guessed_title: None,
            guessed_artist: None,
        };
        TrackRepository::new(self.db.clone())
            .insert(&entry, name, &meta, NOW)
            .unwrap()
    }

    fn events(&self) -> Vec<NewTracks> {
        self.sink
            .payloads(LIBRARY_NEW_TRACKS)
            .into_iter()
            .map(|payload| serde_json::from_value(payload).unwrap())
            .collect()
    }

    fn ids_of(event: &NewTracks) -> Vec<TrackId> {
        event.tracks.iter().map(|track| track.id).collect()
    }
}

#[test]
fn three_downloads_within_the_window_make_one_event() {
    let h = Harness::new(true, true);
    let ids: Vec<TrackId> = ["a.mp3", "b.mp3", "c.mp3"].map(|n| h.add(n)).to_vec();
    h.announcer.push(vec![ids[0]]);
    h.ticks.advance(4_000);
    h.announcer.push(vec![ids[1]]);
    h.ticks.advance(5_000);
    h.announcer.push(vec![ids[2]]);
    h.announcer.tick();
    assert!(h.events().is_empty(), "the window has not passed yet");
    h.ticks.advance(1_000);
    h.announcer.tick();
    h.announcer.tick();
    let events = h.events();
    assert_eq!(events.len(), 1);
    assert_eq!(Harness::ids_of(&events[0]), ids);
}

#[test]
fn a_download_after_the_window_starts_a_new_group() {
    let h = Harness::new(true, true);
    let (a, b) = (h.add("a.mp3"), h.add("b.mp3"));
    h.announcer.push(vec![a]);
    h.ticks.advance(WINDOW_MS);
    h.announcer.tick();
    h.ticks.advance(1_000);
    h.announcer.push(vec![b]);
    h.ticks.advance(WINDOW_MS);
    h.announcer.tick();
    let events = h.events();
    assert_eq!(events.len(), 2);
    assert_eq!(Harness::ids_of(&events[0]), vec![a]);
    assert_eq!(Harness::ids_of(&events[1]), vec![b]);
}

#[test]
fn a_repeated_id_counts_once() {
    let h = Harness::new(true, true);
    let a = h.add("a.mp3");
    h.announcer.push(vec![a, a]);
    h.announcer.push(vec![a]);
    h.ticks.advance(WINDOW_MS);
    h.announcer.tick();
    assert_eq!(Harness::ids_of(&h.events()[0]), vec![a]);
}

#[test]
fn an_id_no_longer_in_the_library_is_dropped() {
    let h = Harness::new(true, true);
    let a = h.add("a.mp3");
    h.announcer.push(vec![a, TrackId(9_999)]);
    h.ticks.advance(WINDOW_MS);
    h.announcer.tick();
    assert_eq!(Harness::ids_of(&h.events()[0]), vec![a]);
}

#[test]
fn a_group_with_nothing_left_emits_nothing() {
    let h = Harness::new(true, false);
    h.announcer.push(vec![TrackId(9_999)]);
    h.ticks.advance(WINDOW_MS);
    h.announcer.tick();
    assert!(h.events().is_empty());
    assert!(h.notifier.0.lock().unwrap().is_empty());
}

#[test]
fn the_notifier_runs_only_when_enabled_and_the_window_is_not_focused() {
    for (enabled, focused, expected) in [
        (true, false, 1),
        (true, true, 0),
        (false, false, 0),
        (false, true, 0),
    ] {
        let h = Harness::new(enabled, focused);
        let a = h.add("a.mp3");
        h.announcer.push(vec![a]);
        h.ticks.advance(WINDOW_MS);
        h.announcer.tick();
        let calls = h.notifier.0.lock().unwrap().clone();
        assert_eq!(calls.len(), expected, "enabled={enabled} focused={focused}");
        if expected == 1 {
            assert_eq!(calls[0], vec![a]);
        }
        assert_eq!(h.events().len(), 1, "the UI event does not depend on them");
    }
}
