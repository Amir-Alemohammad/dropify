mod common;

use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use common::fake_metadata_source::FakeMetadataSource;
use common::recording_sink::RecordingSink;
use common::{copy_fixture, fixture};
use dropify_lib::constants::events::FOLDER_STATUS;
use dropify_lib::db::Database;
use dropify_lib::events::EventEmitter;
use dropify_lib::library::{LibraryDeps, LibraryService, SystemTickClock};
use dropify_lib::metadata::{CoverCache, KnownArtists};
use dropify_lib::paths::AppPaths;
use dropify_lib::settings::SettingsStore;
use dropify_lib::types::{ScanLimits, Settings, Track, TrackId, WatchTiming};
use dropify_lib::watcher::{
    FolderChooser, FolderWatchController, FolderWatcher, NativeWatch, NewTracksSink,
    NotifyWatchStarter, PendingDownloads, PlayableProbe, WatchFailure, WatchHealth, WatchMessage,
    WatchStarter, WatcherDeps,
};
use tempfile::TempDir;

const DEADLINE: Duration = Duration::from_secs(8);
const POLL: Duration = Duration::from_millis(25);

#[derive(Default)]
struct RecordingIds(Mutex<Vec<Vec<TrackId>>>);

impl RecordingIds {
    fn pushes(&self) -> Vec<Vec<TrackId>> {
        self.0.lock().unwrap().clone()
    }

    fn all(&self) -> Vec<TrackId> {
        self.pushes().into_iter().flatten().collect()
    }
}

impl NewTracksSink for RecordingIds {
    fn push(&self, ids: Vec<TrackId>) {
        self.0.lock().unwrap().push(ids);
    }

    fn tick(&self) {}
}

/// The real OS watch, plus the channel it reports into, so a test can deliver an error as if
/// the OS had.
#[derive(Default)]
struct CapturingStarter {
    events: Mutex<Option<Sender<WatchMessage>>>,
}

impl CapturingStarter {
    fn send_error(&self, error: notify::Error) {
        let events = self.events.lock().unwrap();
        let events = events.as_ref().expect("the watch has started");
        events.send(WatchMessage::Events(Err(vec![error]))).unwrap();
    }
}

impl WatchStarter for CapturingStarter {
    fn start(
        &self,
        folder: &Path,
        debounce: Duration,
        events: Sender<WatchMessage>,
    ) -> Result<NativeWatch, WatchFailure> {
        *self.events.lock().unwrap() = Some(events.clone());
        NotifyWatchStarter.start(folder, debounce, events)
    }
}

/// Makes a folder readable again, however the test ends.
struct RestoreMode(PathBuf);

impl Drop for RestoreMode {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
    }
}

struct Harness {
    _home: TempDir,
    root: TempDir,
    events: Arc<RecordingSink>,
    db: Arc<Database>,
    settings: Arc<SettingsStore>,
    starter: Arc<CapturingStarter>,
    source: Arc<FakeMetadataSource>,
    ids: Arc<RecordingIds>,
    library: Arc<LibraryService>,
    health: WatchHealth,
    deps: WatcherDeps,
}

impl Harness {
    fn new() -> Self {
        let root = TempDir::new().unwrap();
        fs::create_dir(root.path().join("music")).unwrap();
        let home = TempDir::new().unwrap();
        let paths = AppPaths::with_root(home.path());
        paths.ensure_dirs().unwrap();
        let settings = Arc::new(SettingsStore::load(&paths));
        let current = settings.get();
        settings
            .update(Settings {
                watched_folder: root.path().join("music").to_string_lossy().into_owned(),
                ..current
            })
            .unwrap();
        let events = Arc::new(RecordingSink::default());
        let pending = PendingDownloads::new();
        let health = WatchHealth::new();
        let limits = ScanLimits {
            min_bytes: 1,
            ..ScanLimits::default()
        };
        let source = Arc::new(FakeMetadataSource::default());
        let db = Arc::new(Database::open_in_memory().unwrap());
        let starter = Arc::new(CapturingStarter::default());
        let mut library_deps = LibraryDeps::new(
            db.clone(),
            settings.clone(),
            EventEmitter::new(events.clone()),
            source.clone(),
            Arc::new(CoverCache::new(&paths.cache_dir().join("covers"))),
            Arc::new(KnownArtists::default()),
        );
        library_deps.limits = limits;
        library_deps.pending = pending.clone();
        library_deps.watch_health = health.clone();
        let library = Arc::new(LibraryService::new(library_deps));
        let ids = Arc::new(RecordingIds::default());
        let deps = WatcherDeps {
            library: library.clone(),
            sink: ids.clone(),
            health: health.clone(),
            pending,
            clock: Arc::new(SystemTickClock::new()),
            probe: Arc::new(PlayableProbe),
            starter: starter.clone(),
            timing: WatchTiming {
                stable_for: Duration::from_millis(300),
                give_up_after: Duration::from_secs(60),
                tick: Duration::from_millis(50),
                poll_interval: Duration::from_millis(300),
                debounce: Duration::from_millis(50),
            },
            limits,
        };
        Self {
            _home: home,
            root,
            events,
            db,
            settings,
            starter,
            source,
            ids,
            library,
            health,
            deps,
        }
    }

    fn music(&self) -> PathBuf {
        self.root.path().join("music")
    }

    fn start(&self) -> FolderWatcher {
        let watcher = FolderWatcher::start(self.music(), self.deps.clone());
        wait_for("the watch to start", || self.health.is_watching());
        watcher
    }

    fn tracks(&self) -> Vec<Track> {
        self.library.list_tracks().unwrap()
    }

    /// A complete file that its writer still has open and has just written.
    fn open_download(&self, fixture_name: &str, name: &str) -> (PathBuf, File) {
        let path = self.music().join(name);
        let mut file = File::create(&path).unwrap();
        file.write_all(&fs::read(fixture(fixture_name)).unwrap())
            .unwrap();
        file.flush().unwrap();
        (path, file)
    }

    fn drop_in(&self, fixture_name: &str, name: &str) {
        copy_fixture(fixture_name, &self.music().join(name));
    }
}

fn wait_for(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + DEADLINE;
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(POLL);
    }
}

/// Writes `fixture_name` into `dest` in chunks with pauses, then closes it.
fn write_slowly(
    fixture_name: &str,
    dest: &Path,
    chunks: usize,
    pause: Duration,
    mut between: impl FnMut(),
) {
    let bytes = fs::read(fixture(fixture_name)).unwrap();
    let mut file = File::create(dest).unwrap();
    for part in bytes.chunks(bytes.len() / chunks + 1) {
        file.write_all(part).unwrap();
        file.flush().unwrap();
        between();
        thread::sleep(pause);
    }
}

#[test]
fn a_file_being_written_is_not_listed_and_is_listed_once_after_it_settles() {
    let h = Harness::new();
    let watcher = h.start();
    let dest = h.music().join("download.mp3");
    write_slowly("tone-cbr.mp3", &dest, 5, Duration::from_millis(150), || {
        wait_for("the path to be pending", || h.deps.pending.contains(&dest));
        h.library.rescan().unwrap();
        assert!(
            h.tracks().is_empty(),
            "listed by a scan while being written"
        );
    });
    wait_for("the track to be listed", || h.tracks().len() == 1);
    thread::sleep(Duration::from_millis(600));
    assert_eq!(h.tracks().len(), 1);
    let listed = h.tracks()[0].id;
    assert_eq!(h.ids.pushes(), vec![vec![listed]]);
    watcher.stop();
}

#[test]
fn a_download_going_on_when_the_watch_starts_is_not_listed_by_the_startup_scan() {
    let h = Harness::new();
    let (_path, file) = h.open_download("tone-cbr.mp3", "running.mp3");
    let watcher = FolderWatcher::start(h.music(), h.deps.clone());
    h.library.rescan().unwrap(); // the start-up scan, which follows the watcher's start
    assert!(h.tracks().is_empty());
    drop(file);
    wait_for("the track once it is closed", || h.tracks().len() == 1);
    watcher.stop();
}

#[test]
fn a_download_going_on_when_polling_begins_is_not_listed() {
    let mut h = Harness::new();
    // Seeded files settle on size alone, so the window must outlast a slow rescan.
    h.deps.timing.stable_for = Duration::from_secs(2);
    let (_path, file) = h.open_download("tone-cbr.mp3", "running.mp3");
    let watcher = FolderWatcher::start_polling(h.music(), h.deps.clone());
    h.library.rescan().unwrap();
    thread::sleep(Duration::from_millis(150)); // its own rescan runs in here, inside the settle window
    assert!(h.tracks().is_empty());
    drop(file);
    watcher.stop();
}

#[test]
fn a_download_going_on_when_the_folder_returns_is_not_listed() {
    let mut h = Harness::new();
    // Seeded files settle on size alone, so the window must outlast a slow rescan.
    h.deps.timing.stable_for = Duration::from_secs(2);
    let watcher = h.start();
    fs::remove_dir_all(h.music()).unwrap();
    wait_for("not watching", || !h.health.is_watching());
    fs::create_dir(h.music()).unwrap();
    let (_path, file) = h.open_download("tone-cbr.mp3", "running.mp3");
    wait_for("watching again", || h.health.is_watching());
    thread::sleep(Duration::from_millis(150)); // the recovery rescan runs in here, inside the settle window
    assert!(h.tracks().is_empty());
    drop(file);
    watcher.stop();
}

#[test]
fn a_download_that_gave_up_is_not_listed_by_a_rescan() {
    let mut h = Harness::new();
    h.deps.timing.give_up_after = Duration::from_millis(700);
    let watcher = h.start();
    let (path, file) = h.open_download("tone-cbr.mp3", "stalled.mp3");
    thread::sleep(Duration::from_millis(1500)); // idle and open for twice the give-up time
    h.library.rescan().unwrap();
    assert!(h.tracks().is_empty());
    assert!(h.deps.pending.contains(&path));
    drop(file); // new activity: it settles and is listed
    wait_for("the track after its close", || h.tracks().len() == 1);
    watcher.stop();
}

#[test]
fn exit_does_not_wait_for_a_scan_the_watcher_is_running() {
    let h = Harness::new();
    let (entered, entered_rx) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let (entered, release_rx) = (Mutex::new(entered), Mutex::new(release_rx));
    h.source.on_read(move |_| {
        let _ = entered.lock().unwrap().send(());
        let _ = release_rx.lock().unwrap().recv();
    });
    let controller = FolderWatchController::new(h.deps.clone());
    controller.start(h.music());
    h.drop_in("tone-cbr.mp3", "song.mp3");
    entered_rx
        .recv_timeout(DEADLINE)
        .expect("the scan to start");
    let started = Instant::now();
    controller.shutdown();
    assert!(started.elapsed() < Duration::from_secs(1));
    drop(release);
    // The detached thread ends once its scan is done; wait so it cannot outlive the test.
    wait_for("the watcher thread to end", || !h.health.is_watching());
}

#[test]
fn deleting_a_file_marks_its_track_missing() {
    let h = Harness::new();
    h.drop_in("tone-cbr.mp3", "song.mp3");
    h.library.rescan().unwrap();
    let watcher = h.start();
    assert_eq!(h.tracks().len(), 1);
    fs::remove_file(h.music().join("song.mp3")).unwrap();
    wait_for("the track to go missing", || h.tracks().is_empty());
    watcher.stop();
}

#[test]
fn renaming_a_file_inside_the_folder_keeps_the_track() {
    let h = Harness::new();
    h.drop_in("tone-cbr.mp3", "old.mp3");
    h.library.rescan().unwrap();
    let id = h.tracks()[0].id;
    let watcher = h.start();
    fs::rename(h.music().join("old.mp3"), h.music().join("new.mp3")).unwrap();
    wait_for("the rename to be noticed", || {
        h.tracks().first().is_some_and(|t| t.rel_path == "new.mp3")
    });
    assert_eq!((h.tracks().len(), h.tracks()[0].id), (1, id));
    assert!(h.ids.all().is_empty(), "a rename is not a new track");
    watcher.stop();
}

#[test]
fn two_downloads_are_announced_once_each() {
    let h = Harness::new();
    let watcher = h.start();
    h.drop_in("tone-cbr.mp3", "a.mp3");
    h.drop_in("tone.flac", "b.flac");
    wait_for("both tracks", || h.tracks().len() == 2);
    thread::sleep(Duration::from_millis(600));
    let mut announced = h.ids.all();
    announced.sort();
    let mut listed: Vec<TrackId> = h.tracks().iter().map(|t| t.id).collect();
    listed.sort();
    assert_eq!(announced, listed);
    watcher.stop();
}

#[test]
fn a_removed_folder_reports_not_watching_and_a_recreated_one_watching_again() {
    let h = Harness::new();
    let watcher = h.start();
    assert_eq!(h.library.folder_status().unwrap().watch_error, None);
    fs::remove_dir_all(h.music()).unwrap();
    wait_for("not watching", || !h.health.is_watching());
    let status = h.library.folder_status().unwrap();
    assert!(!status.watching);
    assert!(status.watch_error.is_some_and(|e| e.contains("missing")));
    h.events.wait_until(FOLDER_STATUS, |payloads| {
        payloads.last().is_some_and(|p| p["watching"] == false)
    });
    fs::create_dir(h.music()).unwrap();
    wait_for("watching again", || h.health.is_watching());
    assert_eq!(h.library.folder_status().unwrap().watch_error, None);
    h.drop_in("tone-cbr.mp3", "after.mp3");
    wait_for("a track after recovery", || h.tracks().len() == 1);
    watcher.stop();
}

#[test]
fn the_polling_fallback_reports_its_reason_and_lists_new_files_once() {
    let h = Harness::new();
    let watcher = FolderWatcher::start_polling(h.music(), h.deps.clone());
    wait_for("the fallback to report", || h.health.error().is_some());
    let status = h.library.folder_status().unwrap();
    assert!(!status.watching);
    assert!(status
        .watch_error
        .is_some_and(|e| e.contains("fs.inotify.max_user_watches")));
    h.drop_in("tone-cbr.mp3", "polled.mp3");
    wait_for("the polled track", || h.tracks().len() == 1);
    thread::sleep(Duration::from_millis(800));
    assert_eq!(h.tracks().len(), 1);
    assert_eq!(h.ids.all().len(), 1);
    fs::remove_file(h.music().join("polled.mp3")).unwrap();
    wait_for("the polled removal", || h.tracks().is_empty());
    watcher.stop();
}

#[test]
fn an_unwatchable_folder_that_exists_is_polled_with_its_reason_and_watched_when_it_recovers() {
    if fs::metadata("/proc/self").unwrap().uid() == 0 {
        return; // root can read any folder
    }
    let h = Harness::new();
    let _restore = RestoreMode(h.music());
    // A folder the process cannot read: the OS watch fails with something other than the limit.
    fs::set_permissions(h.music(), fs::Permissions::from_mode(0o000)).unwrap();
    let watcher = FolderWatcher::start(h.music(), h.deps.clone());
    let status = h.library.folder_status().unwrap();
    assert!(!status.watching);
    fs::set_permissions(h.music(), fs::Permissions::from_mode(0o755)).unwrap();
    let reason = status.watch_error.expect("a reason");
    assert!(reason.starts_with("Could not watch"), "{reason}");
    assert!(!reason.contains("missing"), "{reason}");
    wait_for("the native watch to be retried", || h.health.is_watching());
    assert_eq!(h.health.error(), None);
    watcher.stop();
}

#[test]
fn an_error_the_watch_reports_later_switches_to_polling_with_its_reason() {
    let h = Harness::new();
    let watcher = h.start();
    h.starter
        .send_error(notify::Error::generic("backend failed"));
    wait_for("not watching", || !h.health.is_watching());
    let reason = h.health.error().expect("a reason");
    assert!(reason.contains("backend failed"), "{reason}");
    h.events.wait_until(FOLDER_STATUS, |payloads| {
        payloads.last().is_some_and(|p| p["watching"] == false)
    });
    h.drop_in("tone-cbr.mp3", "while-polling.mp3");
    wait_for("the track, found by polling or the retried watch", || {
        h.tracks().len() == 1
    });
    wait_for("the native watch to be retried", || h.health.is_watching());
    watcher.stop();
}

#[test]
fn stopping_clears_the_health_and_the_pending_set() {
    let h = Harness::new();
    let watcher = h.start();
    watcher.stop();
    assert!(!h.health.is_watching());
    assert_eq!(h.health.error(), None);
    assert!(h.deps.pending.snapshot().is_empty());
}

fn chooser(h: &Harness) -> (FolderChooser, Arc<FolderWatchController>) {
    let controller = Arc::new(FolderWatchController::new(h.deps.clone()));
    controller.start(h.music());
    let chooser = FolderChooser::new(h.library.clone(), controller.clone(), h.settings.clone());
    (chooser, controller)
}

#[test]
fn choosing_a_folder_moves_the_watcher_before_its_scan() {
    let h = Harness::new();
    let (chooser, controller) = chooser(&h);
    let other = h.root.path().join("other");
    fs::create_dir(&other).unwrap();
    chooser.choose(other.to_str().unwrap()).unwrap();
    assert!(controller.is_watching(&other));
    controller.stop();
}

#[test]
fn a_rejected_choice_leaves_the_watcher_alone() {
    let h = Harness::new();
    let (chooser, controller) = chooser(&h);
    let missing = h.root.path().join("not-there");
    assert!(chooser.choose(missing.to_str().unwrap()).is_err());
    assert!(controller.is_watching(&h.music()));
    controller.stop();
}

#[test]
fn a_choice_saved_but_not_scanned_still_moves_the_watcher_to_the_stored_folder() {
    let h = Harness::new();
    let (chooser, controller) = chooser(&h);
    let other = h.root.path().join("other");
    fs::create_dir(&other).unwrap();
    // The scan fails after the new folder has been saved: its tables are gone.
    h.db.with_conn(|conn| Ok(conn.execute_batch("DROP TABLE tracks")?))
        .unwrap();
    assert!(chooser.choose(other.to_str().unwrap()).is_err());
    assert_eq!(PathBuf::from(h.settings.get().watched_folder), other);
    assert!(controller.is_watching(&other));
    controller.stop();
}
