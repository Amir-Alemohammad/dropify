mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use common::copy_fixture;
use common::fake_clock::FakeClock;
use common::fake_metadata_source::FakeMetadataSource;
use dropify_lib::app::AppState;
use dropify_lib::constants::events::{
    FOLDER_STATUS, LIBRARY_CHANGED, LIBRARY_SCAN_FINISHED, LIBRARY_SCAN_PROGRESS,
};
use dropify_lib::db::Database;
use dropify_lib::errors::AppError;
use dropify_lib::events::{EventEmitter, EventSink};
use dropify_lib::library::{
    Clock, LibraryDeps, LibraryService, ProgressThrottle, SystemClock, TickClock,
    TrackMetadataSource,
};
use dropify_lib::metadata::{CoverCache, KnownArtists, TagReader};
use dropify_lib::paths::AppPaths;
use dropify_lib::settings::SettingsStore;
use dropify_lib::types::{
    LibraryChanged, NameSource, ScanLimits, ScanProgress, ScanReport, Settings, TrackMetadata,
};
use serde_json::Value;
use tempfile::TempDir;

const WAIT: Duration = Duration::from_secs(10);

#[derive(Default)]
struct RecordingSink {
    sent: Mutex<Vec<(String, Value)>>,
}

impl RecordingSink {
    fn names(&self) -> Vec<String> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .map(|(n, _)| n.clone())
            .collect()
    }

    fn payloads(&self, name: &str) -> Vec<Value> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .filter(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
            .collect()
    }

    fn count(&self, name: &str) -> usize {
        self.payloads(name).len()
    }
}

impl EventSink for RecordingSink {
    fn send(&self, name: &str, payload: Value) -> Result<(), String> {
        self.sent.lock().unwrap().push((name.to_owned(), payload));
        Ok(())
    }
}

struct Harness {
    _home: TempDir,
    music: TempDir,
    sink: Arc<RecordingSink>,
    source: Arc<FakeMetadataSource>,
    settings: Arc<SettingsStore>,
    service: Arc<LibraryService>,
    known: Arc<KnownArtists>,
    _paths: AppPaths,
}

impl Harness {
    fn new() -> Self {
        let source = Arc::new(FakeMetadataSource::default());
        let metadata = source.clone();
        Self::build(move |_| metadata, source)
    }

    /// `make_metadata` gets the known artists and returns the service's metadata source;
    /// `source` is the recording fake the tests inspect.
    fn build(
        make_metadata: impl FnOnce(Arc<KnownArtists>) -> Arc<dyn TrackMetadataSource>,
        source: Arc<FakeMetadataSource>,
    ) -> Self {
        Self::build_with_clock(make_metadata, source, Arc::new(SystemClock))
    }

    fn with_clock(clock: Arc<dyn Clock>) -> Self {
        let source = Arc::new(FakeMetadataSource::default());
        let metadata = source.clone();
        Self::build_with_clock(move |_| metadata, source, clock)
    }

    fn build_with_clock(
        make_metadata: impl FnOnce(Arc<KnownArtists>) -> Arc<dyn TrackMetadataSource>,
        source: Arc<FakeMetadataSource>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        let music = TempDir::new().unwrap();
        let home = TempDir::new().unwrap();
        let paths = AppPaths::with_root(home.path());
        paths.ensure_dirs().unwrap();
        let settings = Arc::new(SettingsStore::load(&paths));
        let current = settings.get();
        settings
            .update(Settings {
                watched_folder: music.path().to_string_lossy().into_owned(),
                ..current
            })
            .unwrap();
        let sink = Arc::new(RecordingSink::default());
        let known = Arc::new(KnownArtists::default());
        let mut deps = LibraryDeps::new(
            Arc::new(Database::open_in_memory().unwrap()),
            settings.clone(),
            EventEmitter::new(sink.clone()),
            make_metadata(known.clone()),
            Arc::new(CoverCache::new(&paths.cache_dir().join("covers"))),
            known.clone(),
        );
        deps.clock = clock;
        deps.limits = ScanLimits {
            min_bytes: 1,
            ..ScanLimits::default()
        };
        Self {
            _home: home,
            music,
            sink,
            source,
            settings,
            service: Arc::new(LibraryService::new(deps)),
            known,
            _paths: paths,
        }
    }

    fn add(&self, fixture_name: &str, rel: &str) {
        copy_fixture(fixture_name, &self.music.path().join(rel));
    }

    fn watched(&self) -> PathBuf {
        PathBuf::from(self.settings.get().watched_folder)
    }
}

fn other_folder_with(fixture_name: &str, rel: &str) -> TempDir {
    let dir = TempDir::new().unwrap();
    copy_fixture(fixture_name, &dir.path().join(rel));
    dir
}

fn path_str(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[test]
fn start_emits_stored_library_before_scan_finished() {
    let h = Harness::new();
    h.add("tone.flac", "a.flac");
    h.service.rescan().unwrap();
    h.sink.sent.lock().unwrap().clear();

    h.service.start().unwrap().join().unwrap();

    let names = h.sink.names();
    let changed = names.iter().position(|n| n == LIBRARY_CHANGED).unwrap();
    let finished = names
        .iter()
        .position(|n| n == LIBRARY_SCAN_FINISHED)
        .unwrap();
    assert!(changed < finished, "{names:?}");
    let first: LibraryChanged =
        serde_json::from_value(h.sink.payloads(LIBRARY_CHANGED)[0].clone()).unwrap();
    assert_eq!(first.changed.len(), 1);
    assert!(first.removed.is_empty());
    assert_eq!(h.sink.count(FOLDER_STATUS), 2);
}

#[test]
fn start_then_scan_reports_added_tracks_after_the_finished_event() {
    let h = Harness::new();
    h.add("tone.flac", "a.flac");

    h.service.start().unwrap().join().unwrap();

    let names = h.sink.names();
    let finished = names
        .iter()
        .position(|n| n == LIBRARY_SCAN_FINISHED)
        .unwrap();
    let last_changed = names.iter().rposition(|n| n == LIBRARY_CHANGED).unwrap();
    assert!(finished < last_changed, "{names:?}");
    let report: ScanReport =
        serde_json::from_value(h.sink.payloads(LIBRARY_SCAN_FINISHED)[0].clone()).unwrap();
    assert_eq!(report.added, 1);
    let delta: LibraryChanged =
        serde_json::from_value(h.sink.payloads(LIBRARY_CHANGED).pop().unwrap()).unwrap();
    assert_eq!(delta.changed.len(), 1);
    assert_eq!(names.last().unwrap(), FOLDER_STATUS);
}

fn is_new_by_path(h: &Harness) -> Vec<(String, bool)> {
    let mut tracks: Vec<_> = h
        .service
        .list_tracks()
        .unwrap()
        .into_iter()
        .map(|t| (t.rel_path, t.is_new))
        .collect();
    tracks.sort();
    tracks
}

#[test]
fn in_a_first_session_only_songs_found_after_the_first_scan_are_new() {
    let clock = Arc::new(FakeClock::new(1_800_000_000));
    let h = Harness::with_clock(clock.clone());
    h.add("tone.flac", "a.flac");
    h.service.start().unwrap().join().unwrap();
    assert_eq!(is_new_by_path(&h), [("a.flac".to_owned(), false)]);

    clock.advance_days(1);
    h.add("tone.flac", "b.flac");
    h.service.rescan().unwrap();

    assert_eq!(
        is_new_by_path(&h),
        [("a.flac".to_owned(), false), ("b.flac".to_owned(), true)]
    );
    let delta: LibraryChanged =
        serde_json::from_value(h.sink.payloads(LIBRARY_CHANGED).pop().unwrap()).unwrap();
    assert!(delta
        .changed
        .iter()
        .any(|t| t.rel_path == "b.flac" && t.is_new));
}

#[test]
fn a_second_scan_does_not_move_the_first_session_baseline() {
    let clock = Arc::new(FakeClock::new(1_800_000_000));
    let h = Harness::with_clock(clock.clone());
    h.service.start().unwrap().join().unwrap();
    clock.advance_days(1);
    h.add("tone.flac", "b.flac");
    h.service.rescan().unwrap();
    clock.advance_days(1);
    h.service.rescan().unwrap();

    assert_eq!(is_new_by_path(&h), [("b.flac".to_owned(), true)]);
}

#[test]
fn missing_folder_reports_not_exists_and_does_not_scan() {
    let h = Harness::new();
    let gone = h.music.path().join("gone");
    let current = h.settings.get();
    h.settings
        .update(Settings {
            watched_folder: path_str(&gone),
            ..current
        })
        .unwrap();

    assert!(h.service.start().is_none());

    let status = h.service.folder_status().unwrap();
    assert!(!status.exists);
    assert_eq!(status.path, path_str(&gone));
    assert!(!status.watching && status.watch_error.is_none());
    assert_eq!(h.sink.count(LIBRARY_SCAN_FINISHED), 0);
    assert_eq!(h.sink.count(FOLDER_STATUS), 1);
    assert_eq!(h.source.read_count(), 0);
    assert!(matches!(h.service.rescan(), Err(AppError::Folder(_))));
}

#[test]
fn folder_status_counts_formats_and_last_scan() {
    let h = Harness::new();
    h.add("tone.flac", "a.flac");
    h.add("tone.wav", "b.wav");
    h.add("tone-cbr.mp3", "c.mp3");
    assert_eq!(h.service.folder_status().unwrap().last_scan_at, None);

    let report = h.service.rescan().unwrap();

    let status = h.service.folder_status().unwrap();
    assert!(status.exists);
    assert_eq!(status.last_scan_at, Some(report.finished_at));
    let total: u32 = status.counts_by_format.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 3);
    assert_eq!(status.counts_by_format.len(), 3);
}

#[test]
fn choose_folder_scans_the_new_folder_and_saves_it() {
    let h = Harness::new();
    h.add("tone.flac", "a.flac");
    h.service.rescan().unwrap();
    let other = other_folder_with("tone.wav", "b.wav");

    let status = h.service.choose_folder(&path_str(other.path())).unwrap();

    assert_eq!(status.path, path_str(other.path()));
    assert_eq!(h.watched(), other.path());
    let tracks = h.service.list_tracks().unwrap();
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].rel_path, "b.wav");
}

#[test]
fn choose_folder_to_another_folder_does_not_reuse_a_missing_tracks_path() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.service.rescan().unwrap();
    let first_id = h.service.list_tracks().unwrap()[0].id;
    std::fs::remove_file(h.music.path().join("a.mp3")).unwrap();
    h.service.rescan().unwrap();
    assert!(h.service.list_tracks().unwrap().is_empty());
    let other = other_folder_with("tagged.mp3", "a.mp3");

    h.service.choose_folder(&path_str(other.path())).unwrap();

    let tracks = h.service.list_tracks().unwrap();
    assert_eq!(tracks.len(), 1);
    assert_ne!(tracks[0].id, first_id);
}

#[test]
fn rescan_in_the_same_folder_reuses_a_missing_tracks_path() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.service.rescan().unwrap();
    let first_id = h.service.list_tracks().unwrap()[0].id;
    std::fs::remove_file(h.music.path().join("a.mp3")).unwrap();
    h.service.rescan().unwrap();
    h.add("tagged.mp3", "a.mp3");

    h.service.choose_folder(&path_str(&h.watched())).unwrap();

    assert_eq!(h.service.list_tracks().unwrap()[0].id, first_id);
}

#[test]
fn choose_folder_rejects_relative_and_missing_paths() {
    let h = Harness::new();
    let file = h.music.path().join("note.txt");
    std::fs::write(&file, "x").unwrap();
    let before = h.settings.get();

    for bad in [
        "relative/dir".to_owned(),
        path_str(&h.music.path().join("nope")),
        path_str(&file),
    ] {
        assert!(matches!(
            h.service.choose_folder(&bad),
            Err(AppError::InvalidInput(_))
        ));
    }
    assert_eq!(h.settings.get(), before);
}

/// Blocks until `count` requests wait behind the running scan (no fixed sleep).
fn wait_for_waiting(service: &LibraryService, count: usize) {
    let deadline = Instant::now() + WAIT;
    while service.waiting_scans() < count {
        assert!(
            Instant::now() < deadline,
            "requests never queued behind the scan"
        );
        thread::yield_now();
    }
}

struct ArtistSource;

impl TrackMetadataSource for ArtistSource {
    fn read(&self, _abs_path: &Path, file_name: &str) -> Result<TrackMetadata, AppError> {
        Ok(TrackMetadata {
            title: Some(file_name.to_owned()),
            artist: Some("Daft Punk".to_owned()),
            duration_ms: 3_000,
            ..TrackMetadata::default()
        })
    }
}

#[test]
fn scan_refreshes_known_artists_from_the_present_tracks() {
    let h = Harness::build(|_| Arc::new(ArtistSource), Arc::default());
    h.add("tone.flac", "a.flac");
    assert_eq!(h.known.match_prefix("Daft Punk Around"), None);

    h.service.rescan().unwrap();

    assert_eq!(
        h.known.match_prefix("Daft Punk Around").as_deref(),
        Some("Daft Punk")
    );
}

#[test]
fn a_file_scanned_before_its_artist_was_known_gets_the_split_in_the_same_scan() {
    let h = Harness::build(|known| Arc::new(TagReader::new(known)), Arc::default());
    h.add("tagged.mp3", "tagged.mp3");
    h.add("tone-cbr.mp3", "Sara Vahdat Nightfall.mp3");

    h.service.rescan().unwrap();

    let guessed = h
        .service
        .list_tracks()
        .unwrap()
        .into_iter()
        .find(|track| track.file_name == "Sara Vahdat Nightfall.mp3")
        .unwrap();
    assert_eq!(guessed.artist.as_deref(), Some("Sara Vahdat"));
    assert_eq!(guessed.artist_source, NameSource::Guess);
    let published: Vec<LibraryChanged> = h
        .sink
        .payloads(LIBRARY_CHANGED)
        .into_iter()
        .map(|value| serde_json::from_value(value).unwrap())
        .collect();
    assert!(published.last().unwrap().changed.contains(&guessed));
}

struct FakeTicks(Mutex<u64>);

impl TickClock for FakeTicks {
    fn now_ms(&self) -> u64 {
        *self.0.lock().unwrap()
    }
}

#[test]
fn throttle_sends_at_most_ten_per_second_and_always_the_final_one() {
    let ticks = Arc::new(FakeTicks(Mutex::new(0)));
    let throttle = ProgressThrottle::new(10, ticks.clone());
    let mut per_second = [0u32; 3];

    for step in 0..3000u64 {
        *ticks.0.lock().unwrap() = step;
        if throttle.should_send(false) {
            per_second[(step / 1000) as usize] += 1;
        }
    }

    assert_eq!(per_second, [10, 10, 10]);
    assert!(throttle.should_send(true));
}

#[test]
fn progress_events_are_throttled_and_end_with_the_final_one() {
    let h = Harness::new();
    for i in 0..40 {
        h.add("tone.wav", &format!("t{i:02}.wav"));
    }

    h.service.rescan().unwrap();

    let progress: Vec<ScanProgress> = h
        .sink
        .payloads(LIBRARY_SCAN_PROGRESS)
        .into_iter()
        .map(|v| serde_json::from_value(v).unwrap())
        .collect();
    assert!(progress.len() < 40, "{} events", progress.len());
    assert_eq!(progress.last(), Some(&ScanProgress { seen: 40, read: 40 }));
}

/// Metadata hook that parks every read until released, and counts overlapping reads.
struct ReadGate {
    entered: Mutex<Sender<()>>,
    release: Mutex<Receiver<()>>,
    active: AtomicUsize,
    max_active: AtomicUsize,
}

impl ReadGate {
    fn install(source: &FakeMetadataSource) -> (Arc<Self>, Receiver<()>, Sender<()>) {
        let (entered_tx, entered_rx) = channel();
        let (release_tx, release_rx) = channel();
        let gate = Arc::new(Self {
            entered: Mutex::new(entered_tx),
            release: Mutex::new(release_rx),
            active: AtomicUsize::new(0),
            max_active: AtomicUsize::new(0),
        });
        let hook = gate.clone();
        source.on_read(move |_| hook.park());
        (gate, entered_rx, release_tx)
    }

    fn park(&self) {
        let now = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_active.fetch_max(now, Ordering::SeqCst);
        let _ = self.entered.lock().unwrap().send(());
        let _ = self.release.lock().unwrap().recv_timeout(WAIT);
        self.active.fetch_sub(1, Ordering::SeqCst);
    }
}

#[test]
fn a_rescan_during_a_scan_waits_for_it_and_returns_its_report() {
    let h = Harness::new();
    h.add("tone.flac", "a.flac");
    let (gate, entered, release) = ReadGate::install(&h.source);

    let first = {
        let service = h.service.clone();
        thread::spawn(move || service.rescan())
    };
    entered.recv_timeout(WAIT).unwrap();
    let second = {
        let service = h.service.clone();
        thread::spawn(move || service.rescan())
    };
    wait_for_waiting(&h.service, 1);
    release.send(()).unwrap();

    let first = first.join().unwrap().unwrap();
    let second = second.join().unwrap().unwrap();
    assert_eq!(first, second);
    assert_eq!(h.source.read_count(), 1, "the second request ran no scan");
    assert_eq!(gate.max_active.load(Ordering::SeqCst), 1);
}

#[test]
fn choose_folder_during_a_scan_runs_after_it() {
    let h = Harness::new();
    h.add("tone.flac", "a.flac");
    let other = other_folder_with("tone.wav", "b.wav");
    let (gate, entered, release) = ReadGate::install(&h.source);

    let scan = {
        let service = h.service.clone();
        thread::spawn(move || service.rescan())
    };
    entered.recv_timeout(WAIT).unwrap();
    let choose = {
        let service = h.service.clone();
        let path = path_str(other.path());
        thread::spawn(move || service.choose_folder(&path))
    };
    wait_for_waiting(&h.service, 1);
    release.send(()).unwrap();
    release.send(()).unwrap();

    scan.join().unwrap().unwrap();
    choose.join().unwrap().unwrap();
    assert_eq!(gate.max_active.load(Ordering::SeqCst), 1);
    assert_eq!(h.source.read_count(), 2);
}

#[test]
fn list_tracks_does_not_wait_for_a_running_scan() {
    let h = Harness::new();
    h.add("tone.flac", "a.flac");
    h.service.rescan().unwrap();
    h.add("tone.wav", "b.wav");
    let (_gate, entered, release) = ReadGate::install(&h.source);
    let scan = {
        let service = h.service.clone();
        thread::spawn(move || service.rescan())
    };
    entered.recv_timeout(WAIT).unwrap();

    let (done_tx, done_rx) = channel();
    let service = h.service.clone();
    thread::spawn(move || {
        let _ = done_tx.send((service.list_tracks(), service.folder_status()));
    });
    let (tracks, status) = done_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("list_tracks blocked behind the scan");

    assert_eq!(tracks.unwrap().len(), 1);
    assert!(status.unwrap().exists);
    release.send(()).unwrap();
    scan.join().unwrap().unwrap();
}

#[test]
fn a_state_without_a_database_gives_the_stored_error_from_library_commands() {
    let home = TempDir::new().unwrap();
    let paths = AppPaths::with_root(home.path());
    paths.ensure_dirs().unwrap();
    let state = AppState::new(
        paths.clone(),
        SettingsStore::load(&paths),
        EventEmitter::new(Arc::new(RecordingSink::default())),
        Err(AppError::Database("disk is read-only".to_owned())),
    );

    let error = state.library.service().err().unwrap();
    assert!(matches!(&error, AppError::Database(m) if m == "disk is read-only"));
    assert_eq!(error.code(), "database");
}

#[test]
fn choose_folder_to_another_folder_does_not_take_over_a_present_track_by_path() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.service.rescan().unwrap();
    let first_id = h.service.list_tracks().unwrap()[0].id;
    let other = other_folder_with("tagged.mp3", "a.mp3");

    h.service.choose_folder(&path_str(other.path())).unwrap();

    let tracks = h.service.list_tracks().unwrap();
    assert_eq!(tracks.len(), 1);
    assert_ne!(tracks[0].id, first_id);
}

#[test]
fn requests_queued_behind_a_scan_cannot_rescan_the_old_folder_or_skip_reuse_off() {
    let h = Harness::new();
    h.add("tone-cbr.mp3", "a.mp3");
    h.service.rescan().unwrap();
    let first_id = h.service.list_tracks().unwrap()[0].id;
    h.add("tone.wav", "z.wav");
    let other = other_folder_with("tagged.mp3", "a.mp3");
    let (_gate, entered, release) = ReadGate::install(&h.source);
    let scans_before = h.sink.count(LIBRARY_SCAN_FINISHED);

    let parked = {
        let service = h.service.clone();
        thread::spawn(move || service.rescan())
    };
    entered.recv_timeout(WAIT).unwrap();
    let choose = {
        let service = h.service.clone();
        let path = path_str(other.path());
        thread::spawn(move || service.choose_folder(&path))
    };
    wait_for_waiting(&h.service, 1);
    let queued_rescan = {
        let service = h.service.clone();
        thread::spawn(move || service.rescan())
    };
    wait_for_waiting(&h.service, 2);
    release.send(()).unwrap();
    release.send(()).unwrap();

    let parked = parked.join().unwrap().unwrap();
    assert_eq!(queued_rescan.join().unwrap().unwrap(), parked);
    choose.join().unwrap().unwrap();
    // One scan of the old folder (parked, joined by the rescan) and one of the new folder.
    assert_eq!(h.sink.count(LIBRARY_SCAN_FINISHED), scans_before + 2);
    assert_eq!(h.watched(), other.path());
    let tracks = h.service.list_tracks().unwrap();
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].rel_path, "a.mp3");
    assert_ne!(tracks[0].id, first_id);
}
