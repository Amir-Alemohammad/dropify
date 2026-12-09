mod common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use common::copy_fixture;
use common::fake_metadata_source::FakeMetadataSource;
use dropify_lib::constants::events::LIBRARY_CHANGED;
use dropify_lib::db::Database;
use dropify_lib::errors::AppError;
use dropify_lib::events::{EventEmitter, EventSink};
use dropify_lib::library::{LibraryDeps, LibraryService, OverrideRepository, TrackMetadataSource};
use dropify_lib::metadata::{CoverCache, KnownArtists, TagReader};
use dropify_lib::paths::AppPaths;
use dropify_lib::settings::SettingsStore;
use dropify_lib::types::{
    LibraryChanged, NameSource, ScanLimits, Settings, TagEdit, Track, TrackId,
};
use lofty::file::TaggedFileExt;
use lofty::tag::Accessor;
use serde_json::Value;
use tempfile::TempDir;

#[derive(Default)]
struct RecordingSink {
    sent: Mutex<Vec<(String, Value)>>,
}

impl RecordingSink {
    fn payloads(&self, name: &str) -> Vec<Value> {
        let sent = self.sent.lock().unwrap();
        sent.iter()
            .filter(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
            .collect()
    }
}

impl EventSink for RecordingSink {
    fn send(&self, name: &str, payload: Value) -> Result<(), String> {
        self.sent.lock().unwrap().push((name.to_owned(), payload));
        Ok(())
    }
}

const WAIT: Duration = Duration::from_secs(10);
const STALE_MESSAGE: &str = "Couldn't save into the file: it changed since the last scan. \
     Rescan and try again. Your change is saved in Dropify.";

struct Harness {
    _home: TempDir,
    music: TempDir,
    db: Arc<Database>,
    sink: Arc<RecordingSink>,
    known: Arc<KnownArtists>,
    source: Arc<FakeMetadataSource>,
    settings: Arc<SettingsStore>,
    service: Arc<LibraryService>,
}

impl Harness {
    fn new() -> Self {
        let source = Arc::new(FakeMetadataSource::default());
        let metadata = source.clone();
        Self::build(move |_| metadata, source)
    }

    /// The real tag reader (tags, covers, guesses), sharing the harness's known artists.
    fn with_tag_reader() -> Self {
        Self::build(
            |known| Arc::new(TagReader::new(known)),
            Arc::new(FakeMetadataSource::default()),
        )
    }

    /// `make_metadata` gets the known artists and returns the service's metadata source;
    /// `source` is the recording fake the tests inspect.
    fn build(
        make_metadata: impl FnOnce(Arc<KnownArtists>) -> Arc<dyn TrackMetadataSource>,
        source: Arc<FakeMetadataSource>,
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
        let db = Arc::new(Database::open_in_memory().unwrap());
        let sink = Arc::new(RecordingSink::default());
        let known = Arc::new(KnownArtists::default());
        let mut deps = LibraryDeps::new(
            db.clone(),
            settings.clone(),
            EventEmitter::new(sink.clone()),
            make_metadata(known.clone()),
            Arc::new(CoverCache::new(&paths.cache_dir().join("covers"))),
            known.clone(),
        );
        deps.backup_dir = paths.tag_backup_dir();
        deps.limits = ScanLimits {
            min_bytes: 1,
            ..ScanLimits::default()
        };
        Self {
            _home: home,
            music,
            db,
            sink,
            known,
            source,
            settings,
            service: Arc::new(LibraryService::new(deps)),
        }
    }

    fn track_named(&self, file_name: &str) -> Track {
        self.service
            .list_tracks()
            .unwrap()
            .into_iter()
            .find(|track| track.file_name == file_name)
            .unwrap()
    }

    fn wait_for_waiting_scans(&self, count: usize) {
        let started = Instant::now();
        while self.service.waiting_scans() < count {
            assert!(started.elapsed() < WAIT, "no scan started waiting");
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// One scanned track whose title is its file name and that has no artist.
    fn scanned_track(&self) -> Track {
        copy_fixture("tone.flac", &self.music.path().join("a.flac"));
        self.service.rescan().unwrap();
        self.service.list_tracks().unwrap().remove(0)
    }

    /// One scanned track from the fixture `name` copied into the music folder.
    fn scanned_copy(&self, name: &str) -> (Track, std::path::PathBuf) {
        let path = self.music.path().join(name);
        copy_fixture(name, &path);
        self.service.rescan().unwrap();
        (self.service.list_tracks().unwrap().remove(0), path)
    }

    /// Saves "Song" by "Singer" and asks for it to be written into the file.
    fn edit_writing(&self, id: TrackId) -> Result<Track, AppError> {
        self.service.save_tag_edit(TagEdit {
            track_id: id,
            title: Some("Song".to_owned()),
            artist: Some("Singer".to_owned()),
            write_to_file: true,
            file_title: Some("Song".to_owned()),
            file_artist: Some("Singer".to_owned()),
        })
    }

    fn written_at(&self, id: TrackId) -> Option<i64> {
        self.db
            .with_conn(|conn| {
                Ok(conn.query_row(
                    "SELECT written_to_file_at FROM overrides WHERE track_id = ?1",
                    [id.0],
                    |row| row.get(0),
                )?)
            })
            .unwrap()
    }

    fn edit(&self, id: TrackId, title: Option<&str>, artist: Option<&str>) -> Track {
        self.service
            .save_tag_edit(TagEdit {
                track_id: id,
                title: title.map(str::to_owned),
                artist: artist.map(str::to_owned),
                write_to_file: false,
                file_title: None,
                file_artist: None,
            })
            .unwrap()
    }
}

#[test]
fn saving_title_and_artist_clears_needs_tags_and_sets_override_sources() {
    let h = Harness::new();
    let track = h.scanned_track();
    assert!(track.needs_tags);

    let saved = h.edit(track.id, Some("Song"), Some("Singer"));

    assert_eq!(saved.title.as_deref(), Some("Song"));
    assert_eq!(saved.artist.as_deref(), Some("Singer"));
    assert_eq!(saved.title_source, NameSource::Override);
    assert_eq!(saved.artist_source, NameSource::Override);
    assert!(!saved.needs_tags);
    assert_eq!(h.service.list_tracks().unwrap(), vec![saved]);
}

#[test]
fn an_override_survives_a_rescan() {
    let h = Harness::new();
    let track = h.scanned_track();
    let saved = h.edit(track.id, Some("Song"), Some("Singer"));

    h.service.rescan().unwrap();

    assert_eq!(h.service.list_tracks().unwrap(), vec![saved]);
}

#[test]
fn an_empty_field_removes_that_override_field_only() {
    let h = Harness::new();
    let track = h.scanned_track();
    h.edit(track.id, Some("Song"), Some("Singer"));

    let saved = h.edit(track.id, Some("Song"), Some("  "));

    assert_eq!(saved.title_source, NameSource::Override);
    assert_eq!(saved.artist, None);
    assert!(saved.needs_tags);
    let details = h.service.track_details(track.id).unwrap();
    assert_eq!(details.override_title.as_deref(), Some("Song"));
    assert_eq!(details.override_artist, None);
}

#[test]
fn reset_returns_to_the_tag_or_guessed_value_with_the_right_source() {
    let h = Harness::new();
    let track = h.scanned_track();
    h.edit(track.id, Some("Song"), Some("Singer"));

    let reset = h.service.reset_tag_edit(track.id).unwrap();

    assert_eq!(reset, track);
    assert_eq!(reset.title_source, NameSource::Tags);
    assert_eq!(reset.artist, None);
    let details = h.service.track_details(track.id).unwrap();
    assert_eq!(
        (details.override_title, details.override_artist),
        (None, None)
    );
}

#[test]
fn saving_publishes_the_track_and_refreshes_known_artists() {
    let h = Harness::new();
    let track = h.scanned_track();
    let before = h.sink.payloads(LIBRARY_CHANGED).len();

    let saved = h.edit(track.id, Some("Song"), Some("Singer"));

    let sent = h.sink.payloads(LIBRARY_CHANGED);
    assert_eq!(sent.len(), before + 1);
    let delta: LibraryChanged = serde_json::from_value(sent.last().unwrap().clone()).unwrap();
    assert_eq!(delta.changed, vec![saved]);
    assert!(delta.removed.is_empty());
    assert_eq!(h.known.match_prefix("singer").as_deref(), Some("Singer"));
}

#[test]
fn track_details_carry_file_and_source_values() {
    let h = Harness::new();
    let track = h.scanned_track();

    let details = h.service.track_details(track.id).unwrap();

    assert_eq!(details.track, track);
    assert_eq!(
        details.abs_path,
        h.music.path().join("a.flac").to_string_lossy()
    );
    assert!(details.size > 0);
    assert_eq!(details.tag_title.as_deref(), Some("a.flac"));
    assert_eq!(details.tag_artist, None);
}

#[test]
fn unknown_tracks_are_not_found() {
    let h = Harness::new();
    let missing = TrackId(999);

    assert!(matches!(
        h.service.track_details(missing),
        Err(AppError::NotFound(_))
    ));
    assert!(matches!(
        h.service.reset_tag_edit(missing),
        Err(AppError::NotFound(_))
    ));
}

#[test]
fn mark_written_stamps_the_override_row() {
    let h = Harness::new();
    let track = h.scanned_track();
    h.edit(track.id, Some("Song"), None);
    let overrides = OverrideRepository::new(h.db.clone());

    overrides.mark_written(track.id, 1_234).unwrap();

    let stamp: Option<i64> =
        h.db.with_conn(|conn| {
            Ok(conn.query_row(
                "SELECT written_to_file_at FROM overrides WHERE track_id = ?1",
                [track.id.0],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(stamp, Some(1_234));
}

#[test]
fn saving_with_write_to_file_writes_the_tags_and_a_rescan_sees_no_change() {
    let h = Harness::new();
    let (track, path) = h.scanned_copy("tone-cbr.mp3");

    let saved = h.edit_writing(track.id).unwrap();

    let tagged = lofty::read_from_path(&path).unwrap();
    let tag = tagged.primary_tag().unwrap();
    assert_eq!(tag.title().as_deref(), Some("Song"));
    assert_eq!(tag.artist().as_deref(), Some("Singer"));
    assert!(h.written_at(track.id).is_some());
    let report = h.service.rescan().unwrap();
    assert_eq!((report.added, report.updated, report.restored), (0, 0, 0));
    assert_eq!(h.service.list_tracks().unwrap(), vec![saved]);
}

#[test]
fn an_untouched_displayed_artist_is_written_into_the_file_but_never_becomes_an_override() {
    let h = Harness::new();
    let (track, path) = h.scanned_copy("tone-cbr.mp3");

    h.service
        .save_tag_edit(TagEdit {
            track_id: track.id,
            title: Some("New title".to_owned()),
            artist: None,
            write_to_file: true,
            file_title: Some("New title".to_owned()),
            file_artist: Some("Guessed Singer".to_owned()),
        })
        .unwrap();

    let tagged = lofty::read_from_path(&path).unwrap();
    let tag = tagged.primary_tag().unwrap();
    assert_eq!(tag.title().as_deref(), Some("New title"));
    assert_eq!(tag.artist().as_deref(), Some("Guessed Singer"));
    let details = h.service.track_details(track.id).unwrap();
    assert_eq!(details.override_title.as_deref(), Some("New title"));
    assert_eq!(details.override_artist, None);
}

#[test]
fn a_failed_file_write_keeps_the_override_and_still_publishes() {
    let h = Harness::new();
    let (track, path) = h.scanned_copy("tone-cbr.mp3");
    let mut permissions = std::fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&path, permissions).unwrap();
    let before = h.sink.payloads(LIBRARY_CHANGED).len();

    let result = h.edit_writing(track.id);

    match result {
        Err(error @ AppError::TagWrite(_)) => assert_eq!(
            error.to_string(),
            "Couldn't save into the file: it is read-only. Your change is saved in Dropify."
        ),
        other => panic!("expected TagWrite, got {other:?}"),
    }
    let details = h.service.track_details(track.id).unwrap();
    assert_eq!(details.override_title.as_deref(), Some("Song"));
    assert_eq!(h.written_at(track.id), None);
    assert_eq!(h.sink.payloads(LIBRARY_CHANGED).len(), before + 1);
}

#[test]
fn writing_into_a_file_with_a_cover_keeps_its_cover() {
    let h = Harness::with_tag_reader();
    let (track, _) = h.scanned_copy("cover.m4a");
    assert!(track.cover_path.is_some());

    let saved = h.edit_writing(track.id).unwrap();

    let cover = saved.cover_path.clone().expect("a cover after the write");
    assert_ne!(
        Some(&cover),
        track.cover_path.as_ref(),
        "the write changes the fingerprint"
    );
    assert!(std::path::Path::new(&cover).is_file());
    h.service.rescan().unwrap();
    assert_eq!(h.service.list_tracks().unwrap(), vec![saved]);
}

#[test]
fn a_file_replaced_since_the_scan_is_not_written_and_the_override_is_kept() {
    let h = Harness::new();
    let (track, path) = h.scanned_copy("tone-cbr.mp3");
    std::fs::copy(common::fixture("tagged.mp3"), &path).unwrap();
    let replaced = std::fs::read(&path).unwrap();

    let result = h.edit_writing(track.id);

    match result {
        Err(error @ AppError::TagWrite(_)) => assert_eq!(error.to_string(), STALE_MESSAGE),
        other => panic!("expected TagWrite, got {other:?}"),
    }
    assert_eq!(std::fs::read(&path).unwrap(), replaced);
    let details = h.service.track_details(track.id).unwrap();
    assert_eq!(details.override_title.as_deref(), Some("Song"));
    assert_eq!(h.written_at(track.id), None);
}

#[test]
fn a_folder_switched_behind_the_library_never_gets_another_song_written() {
    let h = Harness::new();
    let (track, _) = h.scanned_copy("tone-cbr.mp3");
    let other = TempDir::new().unwrap();
    let same_name = other.path().join("tone-cbr.mp3");
    copy_fixture("tagged.mp3", &same_name);
    let current = h.settings.get();
    h.settings
        .update(Settings {
            watched_folder: other.path().to_string_lossy().into_owned(),
            ..current
        })
        .unwrap();

    let result = h.edit_writing(track.id);

    assert_eq!(result.unwrap_err().to_string(), STALE_MESSAGE);
    assert_eq!(
        std::fs::read(&same_name).unwrap(),
        std::fs::read(common::fixture("tagged.mp3")).unwrap()
    );
}

#[test]
fn a_file_with_only_a_new_modification_time_is_still_written() {
    let h = Harness::new();
    let (track, path) = h.scanned_copy("tone-cbr.mp3");
    let a_day_ago = std::time::SystemTime::now() - Duration::from_secs(86_400);
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(a_day_ago)
        .unwrap();

    h.edit_writing(track.id).unwrap();

    assert!(h.written_at(track.id).is_some());
}

#[test]
fn an_artist_saved_on_one_track_splits_the_guessed_name_of_another() {
    let h = Harness::new();
    copy_fixture("tone.flac", &h.music.path().join("a.flac"));
    copy_fixture("tone.flac", &h.music.path().join("Singer Tune.flac"));
    h.service.rescan().unwrap();
    assert_eq!(h.track_named("Singer Tune.flac").artist, None);
    let edited = h.track_named("a.flac");

    h.edit(edited.id, Some("Song"), Some("Singer"));

    let guessed = h.track_named("Singer Tune.flac");
    assert_eq!(guessed.artist.as_deref(), Some("Singer"));
    assert_eq!(guessed.artist_source, NameSource::Guess);
    let sent = h.sink.payloads(LIBRARY_CHANGED);
    let delta: LibraryChanged = serde_json::from_value(sent.last().unwrap().clone()).unwrap();
    assert!(delta.changed.contains(&guessed), "{:?}", delta.changed);
}

/// Blocks the first metadata read (the refresh after a tag write) until released.
struct BlockedRead {
    armed: AtomicBool,
    started: Mutex<Sender<()>>,
    release: Mutex<Receiver<()>>,
}

impl BlockedRead {
    fn install(source: &FakeMetadataSource) -> (Receiver<()>, Sender<()>) {
        let (started_tx, started_rx) = channel();
        let (release_tx, release_rx) = channel();
        let blocked = Arc::new(Self {
            armed: AtomicBool::new(true),
            started: Mutex::new(started_tx),
            release: Mutex::new(release_rx),
        });
        source.on_read(move |_| blocked.block_once());
        (started_rx, release_tx)
    }

    fn block_once(&self) {
        if self.armed.swap(false, Ordering::SeqCst) {
            self.started.lock().unwrap().send(()).unwrap();
            self.release.lock().unwrap().recv_timeout(WAIT).unwrap();
        }
    }
}

#[test]
fn a_rescan_asked_for_during_a_file_write_waits_for_it_and_keeps_the_edit() {
    let h = Harness::new();
    let (track, _) = h.scanned_copy("tone-cbr.mp3");
    let (started, release) = BlockedRead::install(&h.source);
    let service = h.service.clone();
    let edit = thread::spawn(move || {
        service.save_tag_edit(TagEdit {
            track_id: track.id,
            title: Some("Song".to_owned()),
            artist: Some("Singer".to_owned()),
            write_to_file: true,
            file_title: Some("Song".to_owned()),
            file_artist: Some("Singer".to_owned()),
        })
    });
    started.recv_timeout(WAIT).unwrap();
    let service = h.service.clone();
    let scan = thread::spawn(move || service.rescan());
    h.wait_for_waiting_scans(1);
    assert!(!scan.is_finished(), "the scan must wait for the edit");

    release.send(()).unwrap();
    let saved = edit.join().unwrap().unwrap();
    let report = scan.join().unwrap().unwrap();

    assert_eq!((report.added, report.updated), (0, 0));
    assert_eq!(h.service.list_tracks().unwrap(), vec![saved.clone()]);
    let last: LibraryChanged =
        serde_json::from_value(h.sink.payloads(LIBRARY_CHANGED).last().unwrap().clone()).unwrap();
    assert_eq!(last.changed, vec![saved]);
}

/// The `args` object the UI's `TagService.save` sends, exactly as the Vitest flow test
/// (src/components/__tests__/TagEditFlow.test.tsx) records it at `invoke`.
fn ui_save_args(track_id: TrackId, write_to_file: bool) -> Value {
    let shown = |text: &str| write_to_file.then(|| text.to_owned());
    serde_json::json!({
        "edit": {
            "track_id": track_id.0,
            "title": "New title",
            "artist": "New artist",
            "write_to_file": write_to_file,
            "file_title": shown("New title"),
            "file_artist": shown("New artist"),
        }
    })
}

#[test]
fn the_ui_save_payload_deserializes_under_the_edit_argument_and_is_stored() {
    let h = Harness::new();
    let track = h.scanned_track();
    // `save_tag_edit(edit: TagEdit)` with rename_all = "snake_case" reads the `edit` key.
    let edit: TagEdit = serde_json::from_value(ui_save_args(track.id, false)["edit"].clone())
        .expect("the UI payload must deserialize into TagEdit");

    h.service.save_tag_edit(edit).unwrap();

    let details = h.service.track_details(track.id).unwrap();
    assert_eq!(details.override_title.as_deref(), Some("New title"));
    assert_eq!(details.override_artist.as_deref(), Some("New artist"));
}

#[test]
fn the_ui_save_payload_with_the_file_box_ticked_writes_the_file() {
    let h = Harness::new();
    let (track, path) = h.scanned_copy("tone-cbr.mp3");
    let edit: TagEdit =
        serde_json::from_value(ui_save_args(track.id, true)["edit"].clone()).unwrap();

    h.service.save_tag_edit(edit).unwrap();

    let tagged = lofty::read_from_path(&path).unwrap();
    let tag = tagged.primary_tag().unwrap();
    assert_eq!(tag.title().as_deref(), Some("New title"));
    assert_eq!(tag.artist().as_deref(), Some("New artist"));
    assert!(h.written_at(track.id).is_some());
}
