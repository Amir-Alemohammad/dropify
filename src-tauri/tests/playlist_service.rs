mod common;

use std::path::PathBuf;
use std::sync::Arc;

use common::fake_clock::FakeClock;
use common::recording_sink::RecordingSink;
use dropify_lib::app::AppState;
use dropify_lib::constants::events::{LIBRARY_CHANGED, PLAYLISTS_CHANGED};
use dropify_lib::db::Database;
use dropify_lib::errors::AppError;
use dropify_lib::events::EventEmitter;
use dropify_lib::library::{TrackCatalog, TrackRepository};
use dropify_lib::metadata::CoverCache;
use dropify_lib::paths::AppPaths;
use dropify_lib::playlists::PlaylistService;
use dropify_lib::settings::SettingsStore;
use dropify_lib::types::{
    AudioFormat, FileEntry, LibraryChanged, Playlist, TrackId, TrackMetadata,
};
use tempfile::TempDir;

const NOW: i64 = 1_700_000_000;

struct Fixture {
    db: Arc<Database>,
    tracks: TrackRepository,
    sink: Arc<RecordingSink>,
    service: PlaylistService,
    _covers: TempDir,
}

fn service_on(db: &Arc<Database>, sink: &Arc<RecordingSink>, covers: &TempDir) -> PlaylistService {
    let catalog = Arc::new(TrackCatalog::new(
        db.clone(),
        Arc::new(CoverCache::new(covers.path())),
        Arc::new(FakeClock::new(NOW)),
    ));
    PlaylistService::new(
        db.clone(),
        Arc::new(FakeClock::new(NOW)),
        catalog,
        EventEmitter::new(sink.clone()),
    )
}

fn setup() -> Fixture {
    let db = Arc::new(Database::open_in_memory().unwrap());
    let sink = Arc::new(RecordingSink::default());
    let covers = TempDir::new().unwrap();
    Fixture {
        tracks: TrackRepository::new(db.clone()),
        service: service_on(&db, &sink, &covers),
        db,
        sink,
        _covers: covers,
    }
}

fn entry(rel_path: &str) -> FileEntry {
    FileEntry {
        rel_path: rel_path.to_owned(),
        abs_path: PathBuf::from("/music").join(rel_path),
        size: 1,
        modified_at: 1,
        format: AudioFormat::Mp3,
    }
}

fn insert(tracks: &TrackRepository, rel_path: &str) -> TrackId {
    let metadata = TrackMetadata {
        title: None,
        artist: None,
        album: None,
        duration_ms: 1_000,
        bitrate: None,
        has_cover: false,
        guessed_title: None,
        guessed_artist: None,
    };
    tracks
        .insert(&entry(rel_path), rel_path, &metadata, NOW)
        .unwrap()
}

fn insert_many(tracks: &TrackRepository, count: usize) -> Vec<TrackId> {
    (0..count)
        .map(|n| insert(tracks, &format!("t{n}.mp3")))
        .collect()
}

fn with_tracks(f: &Fixture, count: usize) -> (Playlist, Vec<TrackId>) {
    let ids = insert_many(&f.tracks, count);
    let playlist = f.service.create("Mix").unwrap();
    f.service.add(playlist.id, &ids, true).unwrap();
    (playlist, ids)
}

fn order(f: &Fixture, playlist_id: i64) -> Vec<TrackId> {
    let all = f.service.list().unwrap();
    all.into_iter()
        .find(|p| p.id == playlist_id)
        .unwrap()
        .track_ids
}

fn stored_positions(db: &Database, playlist_id: i64) -> Vec<i64> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT position FROM playlist_items WHERE playlist_id = ?1 ORDER BY position",
        )?;
        let rows = stmt.query_map([playlist_id], |row| row.get::<_, i64>(0))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    })
    .unwrap()
}

fn is_invalid_name(error: AppError) -> bool {
    error.code() == "invalid_name"
}

#[test]
fn name_is_trimmed() {
    let f = setup();
    assert_eq!(
        f.service.create("  Road trip \n").unwrap().name,
        "Road trip"
    );
}

#[test]
fn empty_and_blank_names_are_rejected() {
    let f = setup();
    assert!(is_invalid_name(f.service.create("").unwrap_err()));
    assert!(is_invalid_name(f.service.create("   ").unwrap_err()));
}

#[test]
fn eighty_characters_pass_and_eighty_one_fail() {
    let f = setup();
    assert!(f.service.create(&"a".repeat(80)).is_ok());
    assert!(is_invalid_name(
        f.service.create(&"a".repeat(81)).unwrap_err()
    ));
}

#[test]
fn length_counts_characters_not_bytes() {
    let f = setup();
    assert!(f.service.create(&"ب".repeat(80)).is_ok());
}

#[test]
fn persian_name_is_accepted() {
    let f = setup();
    assert_eq!(f.service.create("آهنگ‌های من").unwrap().name, "آهنگ‌های من");
}

#[test]
fn rename_validates_too() {
    let f = setup();
    let playlist = f.service.create("Old").unwrap();
    assert!(is_invalid_name(
        f.service.rename(playlist.id, " ").unwrap_err()
    ));
    assert_eq!(f.service.rename(playlist.id, " New ").unwrap().name, "New");
}

#[test]
fn two_playlists_may_share_a_name() {
    let f = setup();
    let first = f.service.create("Same").unwrap();
    let second = f.service.create("Same").unwrap();
    assert_ne!(first.id, second.id);
    assert_eq!(f.service.list().unwrap().len(), 2);
}

#[test]
fn adding_an_existing_track_without_duplicates_skips_it() {
    let f = setup();
    let id = insert(&f.tracks, "a.mp3");
    let playlist = f.service.create("Mix").unwrap();
    f.service.add(playlist.id, &[id], false).unwrap();

    let result = f.service.add(playlist.id, &[id], false).unwrap();

    assert_eq!((result.added, result.skipped_duplicates), (0, 1));
    assert_eq!(order(&f, playlist.id), vec![id]);
}

#[test]
fn adding_an_existing_track_with_duplicates_allowed_adds_it() {
    let f = setup();
    let id = insert(&f.tracks, "a.mp3");
    let playlist = f.service.create("Mix").unwrap();
    f.service.add(playlist.id, &[id], false).unwrap();

    let result = f.service.add(playlist.id, &[id], true).unwrap();

    assert_eq!((result.added, result.skipped_duplicates), (1, 0));
    assert_eq!(order(&f, playlist.id), vec![id, id]);
}

#[test]
fn multi_add_skips_duplicates_and_counts_them() {
    let f = setup();
    let ids = insert_many(&f.tracks, 3);
    let playlist = f.service.create("Mix").unwrap();
    f.service.add(playlist.id, &[ids[0]], false).unwrap();

    let result = f
        .service
        .add(playlist.id, &[ids[0], ids[1], ids[2], ids[1]], false)
        .unwrap();

    assert_eq!((result.added, result.skipped_duplicates), (2, 2));
    assert_eq!(order(&f, playlist.id), vec![ids[0], ids[1], ids[2]]);
}

#[test]
fn move_last_to_first_keeps_positions_dense() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 4);

    f.service.move_item(playlist.id, 3, 0).unwrap();

    assert_eq!(order(&f, playlist.id), vec![ids[3], ids[0], ids[1], ids[2]]);
    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1, 2, 3]);
}

#[test]
fn move_first_to_last_keeps_positions_dense() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 4);

    f.service.move_item(playlist.id, 0, 3).unwrap();

    assert_eq!(order(&f, playlist.id), vec![ids[1], ids[2], ids[3], ids[0]]);
    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1, 2, 3]);
}

#[test]
fn removing_from_the_middle_keeps_positions_dense() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 4);

    f.service.remove(playlist.id, 1).unwrap();

    assert_eq!(order(&f, playlist.id), vec![ids[0], ids[2], ids[3]]);
    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1, 2]);
}

#[test]
fn out_of_range_index_is_invalid_input() {
    let f = setup();
    let (playlist, _) = with_tracks(&f, 2);
    assert_eq!(
        f.service.remove(playlist.id, 2).unwrap_err().code(),
        "invalid_input"
    );
    assert_eq!(
        f.service.move_item(playlist.id, 0, 2).unwrap_err().code(),
        "invalid_input"
    );
}

#[test]
fn order_survives_reopening_the_database() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("library.db");
    let covers = TempDir::new().unwrap();
    let sink = Arc::new(RecordingSink::default());
    let (playlist_id, expected) = {
        let db = Arc::new(Database::open(&path).unwrap());
        let tracks = TrackRepository::new(db.clone());
        let service = service_on(&db, &sink, &covers);
        let ids = insert_many(&tracks, 4);
        let playlist = service.create("Mix").unwrap();
        service.add(playlist.id, &ids, true).unwrap();
        service.move_item(playlist.id, 3, 0).unwrap();
        service.remove(playlist.id, 2).unwrap();
        (playlist.id, vec![ids[3], ids[0], ids[2]])
    };

    let db = Arc::new(Database::open(&path).unwrap());
    let service = service_on(&db, &sink, &covers);

    let reloaded = service.list().unwrap();
    assert_eq!(reloaded[0].id, playlist_id);
    assert_eq!(reloaded[0].track_ids, expected);
}

#[test]
fn move_playlist_reorders_the_sidebar() {
    let f = setup();
    let a = f.service.create("A").unwrap();
    let b = f.service.create("B").unwrap();
    let c = f.service.create("C").unwrap();

    f.service.move_playlist(2, 0).unwrap();

    let all = f.service.list().unwrap();
    let ids: Vec<i64> = all.iter().map(|p| p.id).collect();
    assert_eq!(ids, vec![c.id, a.id, b.id]);
    let positions: Vec<u32> = all.iter().map(|p| p.position).collect();
    assert_eq!(positions, vec![0, 1, 2]);
}

#[test]
fn delete_removes_rows_and_keeps_tracks() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 2);
    let other = f.service.create("Other").unwrap();

    f.service.delete(playlist.id).unwrap();

    assert_eq!(f.service.list().unwrap().len(), 1);
    assert_eq!(f.service.list().unwrap()[0].position, 0);
    assert!(stored_positions(&f.db, playlist.id).is_empty());
    assert_eq!(f.tracks.list_present().unwrap().len(), ids.len());
    assert_eq!(f.service.list().unwrap()[0].id, other.id);
}

#[test]
fn missing_track_is_hidden_but_its_row_returns_with_the_file() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 3);
    f.tracks.mark_missing(&[ids[1]], NOW).unwrap();

    assert_eq!(order(&f, playlist.id), vec![ids[0], ids[2]]);
    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1, 2]);

    f.service.remove(playlist.id, 1).unwrap();
    f.service.add(playlist.id, &[ids[0]], true).unwrap();
    f.tracks.restore(ids[1], &entry("t1.mp3")).unwrap();

    assert_eq!(order(&f, playlist.id), vec![ids[0], ids[1], ids[0]]);
}

#[test]
fn indexes_count_present_tracks_only() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 3);
    f.tracks.mark_missing(&[ids[0]], NOW).unwrap();

    f.service.move_item(playlist.id, 1, 0).unwrap();

    assert_eq!(order(&f, playlist.id), vec![ids[2], ids[1]]);
    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1, 2]);
}

#[test]
fn every_mutation_emits_playlists_changed() {
    let f = setup();
    let id = insert(&f.tracks, "a.mp3");
    let playlist = f.service.create("Mix").unwrap();
    assert_eq!(f.sink.count(PLAYLISTS_CHANGED), 1);
    f.service.add(playlist.id, &[id], true).unwrap();
    f.service.rename(playlist.id, "Mix 2").unwrap();
    f.service.remove(playlist.id, 0).unwrap();
    f.service.delete(playlist.id).unwrap();
    assert_eq!(f.sink.count(PLAYLISTS_CHANGED), 5);
    let last = f.sink.payloads(PLAYLISTS_CHANGED).pop().unwrap();
    assert_eq!(last, serde_json::json!([]));
}

#[test]
fn toggle_like_returns_the_track_and_announces_it() {
    let f = setup();
    let id = insert(&f.tracks, "a.mp3");

    let liked = f.service.toggle_like(id).unwrap();

    assert!(liked.liked);
    assert_eq!(liked.liked_at, Some(NOW));
    let payload = f.sink.payloads(LIBRARY_CHANGED).pop().unwrap();
    let change: LibraryChanged = serde_json::from_value(payload).unwrap();
    assert_eq!(change.changed, vec![liked]);

    let unliked = f.service.toggle_like(id).unwrap();
    assert!(!unliked.liked);
    assert_eq!(unliked.liked_at, None);
}

#[test]
fn liking_a_missing_track_is_not_found() {
    let f = setup();
    let id = insert(&f.tracks, "a.mp3");
    f.tracks.mark_missing(&[id], NOW).unwrap();
    assert_eq!(f.service.toggle_like(id).unwrap_err().code(), "not_found");
}

fn purge(f: &Fixture, id: TrackId) {
    f.tracks.mark_missing(&[id], NOW).unwrap();
    assert_eq!(f.tracks.purge_missing_older_than(NOW + 1).unwrap(), 1);
}

#[test]
fn purging_a_middle_track_keeps_positions_dense_and_add_works() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 3);

    purge(&f, ids[1]);

    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1]);
    let extra = insert(&f.tracks, "extra.mp3");
    f.service.add(playlist.id, &[extra], true).unwrap();
    assert_eq!(order(&f, playlist.id), vec![ids[0], ids[2], extra]);
    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1, 2]);
}

#[test]
fn purging_the_last_track_lets_add_work() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 3);

    purge(&f, ids[2]);

    let extra = insert(&f.tracks, "extra.mp3");
    f.service.add(playlist.id, &[extra], true).unwrap();
    assert_eq!(order(&f, playlist.id), vec![ids[0], ids[1], extra]);
    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1, 2]);
}

#[test]
fn purging_a_track_in_two_playlists_closes_both_gaps() {
    let f = setup();
    let (first, ids) = with_tracks(&f, 3);
    let second = f.service.create("Other").unwrap();
    f.service
        .add(second.id, &[ids[2], ids[0], ids[1]], true)
        .unwrap();

    purge(&f, ids[0]);

    assert_eq!(stored_positions(&f.db, first.id), vec![0, 1]);
    assert_eq!(stored_positions(&f.db, second.id), vec![0, 1]);
    assert_eq!(order(&f, second.id), vec![ids[2], ids[1]]);
}

#[test]
fn hidden_row_between_the_targets() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 4);
    f.tracks.mark_missing(&[ids[1]], NOW).unwrap();

    f.service.move_item(playlist.id, 0, 2).unwrap();
    assert_eq!(order(&f, playlist.id), vec![ids[2], ids[3], ids[0]]);
    f.service.move_item(playlist.id, 2, 0).unwrap();
    assert_eq!(order(&f, playlist.id), vec![ids[0], ids[2], ids[3]]);
    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1, 2, 3]);
}

#[test]
fn hidden_row_after_the_targets_and_move_to_the_very_end() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 4);
    f.tracks.mark_missing(&[ids[3]], NOW).unwrap();

    f.service.move_item(playlist.id, 0, 2).unwrap();

    assert_eq!(order(&f, playlist.id), vec![ids[1], ids[2], ids[0]]);
    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1, 2, 3]);
}

#[test]
fn remove_past_a_hidden_row_removes_the_right_track() {
    let f = setup();
    let (playlist, ids) = with_tracks(&f, 4);
    f.tracks.mark_missing(&[ids[1]], NOW).unwrap();

    f.service.remove(playlist.id, 1).unwrap();

    assert_eq!(order(&f, playlist.id), vec![ids[0], ids[3]]);
    assert_eq!(stored_positions(&f.db, playlist.id), vec![0, 1, 2]);
}

#[test]
fn add_rejects_unknown_playlist_and_missing_track() {
    let f = setup();
    let id = insert(&f.tracks, "a.mp3");
    assert_eq!(
        f.service.add(99, &[], true).unwrap_err().code(),
        "not_found"
    );
    assert_eq!(
        f.service.add(99, &[id], true).unwrap_err().code(),
        "not_found"
    );
    let playlist = f.service.create("Mix").unwrap();
    f.tracks.mark_missing(&[id], NOW).unwrap();
    assert_eq!(
        f.service.add(playlist.id, &[id], true).unwrap_err().code(),
        "not_found"
    );
    assert!(order(&f, playlist.id).is_empty());
}

#[test]
fn a_state_without_a_database_gives_the_stored_error_from_playlist_commands() {
    let home = TempDir::new().unwrap();
    let paths = AppPaths::with_root(home.path());
    paths.ensure_dirs().unwrap();
    let state = AppState::new(
        paths.clone(),
        SettingsStore::load(&paths),
        EventEmitter::new(Arc::new(RecordingSink::default())),
        Err(AppError::Database("disk is read-only".to_owned())),
    );

    let error = state.playlists.service().err().unwrap();

    assert!(matches!(&error, AppError::Database(m) if m == "disk is read-only"));
}
