mod common;

use std::sync::{Arc, Mutex};

use common::copy_fixture;
use common::fake_metadata_source::FakeMetadataSource;
use dropify_lib::constants::events::LIBRARY_CHANGED;
use dropify_lib::db::Database;
use dropify_lib::errors::AppError;
use dropify_lib::events::{EventEmitter, EventSink};
use dropify_lib::library::{LibraryDeps, LibraryService, OverrideRepository};
use dropify_lib::metadata::{CoverCache, KnownArtists};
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

struct Harness {
    _home: TempDir,
    music: TempDir,
    db: Arc<Database>,
    sink: Arc<RecordingSink>,
    known: Arc<KnownArtists>,
    service: LibraryService,
}

impl Harness {
    fn new() -> Self {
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
            settings,
            EventEmitter::new(sink.clone()),
            Arc::new(FakeMetadataSource::default()),
            Arc::new(CoverCache::new(&paths.cache_dir().join("covers"))),
            known.clone(),
        );
        deps.backup_dir = paths.cache_dir().join("tag-backups");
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
            service: LibraryService::new(deps),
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

    fn edit_writing(&self, id: TrackId) -> Result<Track, AppError> {
        self.service.save_tag_edit(TagEdit {
            track_id: id,
            title: Some("Song".to_owned()),
            artist: Some("Singer".to_owned()),
            write_to_file: true,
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
