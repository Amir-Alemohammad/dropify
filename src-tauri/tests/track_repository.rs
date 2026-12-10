use std::path::PathBuf;
use std::sync::Arc;

use dropify_lib::db::Database;
use dropify_lib::library::TrackRepository;
use dropify_lib::types::{AudioFormat, FileEntry, TrackId, TrackMetadata};

const NOW: i64 = 1_700_000_000;
const DAY: i64 = 86_400;

fn setup() -> (Arc<Database>, TrackRepository) {
    let db = Arc::new(Database::open_in_memory().unwrap());
    (db.clone(), TrackRepository::new(db))
}

fn entry(rel_path: &str, size: u64) -> FileEntry {
    FileEntry {
        rel_path: rel_path.to_owned(),
        abs_path: PathBuf::from("/music").join(rel_path),
        size,
        modified_at: 1_600_000_000_000,
        format: AudioFormat::Mp3,
    }
}

fn metadata() -> TrackMetadata {
    TrackMetadata {
        title: Some("Tag Title".into()),
        artist: Some("Tag Artist".into()),
        album: Some("Album".into()),
        duration_ms: 3_000,
        bitrate: Some(128),
        has_cover: true,
        guessed_title: Some("Guess Title".into()),
        guessed_artist: None,
    }
}

fn insert(repo: &TrackRepository, rel_path: &str, fingerprint: &str) -> TrackId {
    repo.insert(&entry(rel_path, 500), fingerprint, &metadata(), NOW)
        .unwrap()
}

fn mark_missing_at(repo: &TrackRepository, id: TrackId, at: i64) {
    repo.mark_missing(&[id], at).unwrap();
}

#[test]
fn insert_then_find_by_rel_path_returns_every_stored_field() {
    let (_db, repo) = setup();
    let id = insert(&repo, "a/song.mp3", "fp1");

    let row = repo.find_by_rel_path("a/song.mp3").unwrap().unwrap();

    assert_eq!(row.id, id);
    assert_eq!(row.size, 500);
    assert_eq!(row.file_modified_at, 1_600_000_000_000);
    assert_eq!(row.fingerprint, "fp1");
    assert_eq!(row.format, AudioFormat::Mp3);
    assert_eq!(row.duration_ms, 3_000);
    assert_eq!(row.bitrate, Some(128));
    assert_eq!(row.tag_title.as_deref(), Some("Tag Title"));
    assert_eq!(row.tag_artist.as_deref(), Some("Tag Artist"));
    assert_eq!(row.tag_album.as_deref(), Some("Album"));
    assert!(row.has_cover);
    assert_eq!(row.guessed_title.as_deref(), Some("Guess Title"));
    assert_eq!(row.guessed_artist, None);
    assert_eq!(row.override_title, None);
    assert_eq!(row.first_seen_at, NOW);
    assert_eq!(row.missing_since, None);
    assert_eq!(repo.get(id).unwrap().unwrap(), row);
}

#[test]
fn find_returns_none_for_unknown_path_and_id() {
    let (_db, repo) = setup();
    assert!(repo.find_by_rel_path("nope.mp3").unwrap().is_none());
    assert!(repo.get(TrackId(99)).unwrap().is_none());
}

#[test]
fn update_file_replaces_file_and_tag_fields_but_keeps_first_seen() {
    let (_db, repo) = setup();
    let id = insert(&repo, "song.mp3", "fp1");
    let changed = TrackMetadata {
        title: Some("New".into()),
        duration_ms: 9_000,
        ..TrackMetadata::default()
    };

    repo.update_file(id, &entry("song.mp3", 777), "fp1", &changed)
        .unwrap();

    let row = repo.get(id).unwrap().unwrap();
    assert_eq!(row.size, 777);
    assert_eq!(row.duration_ms, 9_000);
    assert_eq!(row.tag_title.as_deref(), Some("New"));
    assert_eq!(row.tag_artist, None);
    assert_eq!(row.first_seen_at, NOW);
}

#[test]
fn mark_missing_hides_track_from_list_present() {
    let (_db, repo) = setup();
    let keep = insert(&repo, "keep.mp3", "fp1");
    let gone = insert(&repo, "gone.mp3", "fp2");

    mark_missing_at(&repo, gone, NOW + 5);

    let present: Vec<TrackId> = repo.list_present().unwrap().iter().map(|r| r.id).collect();
    assert_eq!(present, vec![keep]);
    assert_eq!(
        repo.get(gone).unwrap().unwrap().missing_since,
        Some(NOW + 5)
    );
}

#[test]
fn mark_missing_keeps_the_first_missing_time() {
    let (_db, repo) = setup();
    let id = insert(&repo, "gone.mp3", "fp1");

    mark_missing_at(&repo, id, NOW + 5);
    mark_missing_at(&repo, id, NOW + 500);

    assert_eq!(repo.get(id).unwrap().unwrap().missing_since, Some(NOW + 5));
}

#[test]
fn find_missing_by_fingerprint_ignores_present_and_other_fingerprints() {
    let (_db, repo) = setup();
    let missing = insert(&repo, "a.mp3", "same");
    insert(&repo, "b.mp3", "same");
    let other = insert(&repo, "c.mp3", "other");
    mark_missing_at(&repo, missing, NOW + 1);
    mark_missing_at(&repo, other, NOW + 1);

    let found = repo.find_missing_by_fingerprint("same").unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, missing);
}

#[test]
fn restore_brings_track_back_with_same_id_and_new_location() {
    let (_db, repo) = setup();
    let id = insert(&repo, "old/song.mp3", "fp1");
    mark_missing_at(&repo, id, NOW + 1);

    repo.restore(id, &entry("new/song.mp3", 600)).unwrap();

    let row = repo.get(id).unwrap().unwrap();
    assert_eq!(row.rel_path, "new/song.mp3");
    assert_eq!(row.size, 600);
    assert_eq!(row.missing_since, None);
    assert_eq!(row.first_seen_at, NOW);
    let present: Vec<TrackId> = repo.list_present().unwrap().iter().map(|r| r.id).collect();
    assert_eq!(present, vec![id]);
}

#[test]
fn purge_removes_only_rows_missing_longer_than_the_cutoff() {
    let (_db, repo) = setup();
    let cutoff = NOW;
    let old = insert(&repo, "old.mp3", "fp1");
    let recent = insert(&repo, "recent.mp3", "fp2");
    let present = insert(&repo, "present.mp3", "fp3");
    mark_missing_at(&repo, old, cutoff - 91 * DAY);
    mark_missing_at(&repo, recent, cutoff + DAY);

    let removed = repo.purge_missing_older_than(cutoff).unwrap();

    assert_eq!(removed, 1);
    assert!(repo.get(old).unwrap().is_none());
    assert!(repo.get(recent).unwrap().is_some());
    assert!(repo.get(present).unwrap().is_some());
}

#[test]
fn purge_deletes_the_overrides_of_removed_tracks() {
    let (db, repo) = setup();
    let old = insert(&repo, "old.mp3", "fp1");
    let kept = insert(&repo, "kept.mp3", "fp2");
    db.with_conn(|conn| {
        for id in [old, kept] {
            conn.execute(
                "INSERT INTO overrides (track_id, title) VALUES (?1, 'Mine')",
                [id.0],
            )?;
        }
        Ok(())
    })
    .unwrap();
    mark_missing_at(&repo, old, NOW - 100 * DAY);

    repo.purge_missing_older_than(NOW).unwrap();

    let remaining: Vec<i64> = db
        .with_conn(|conn| {
            let mut stmt = conn.prepare("SELECT track_id FROM overrides")?;
            let ids = stmt.query_map([], |r| r.get(0))?;
            Ok(ids.collect::<Result<_, _>>()?)
        })
        .unwrap();
    assert_eq!(remaining, vec![kept.0]);
}

#[test]
fn overrides_are_joined_into_the_row() {
    let (db, repo) = setup();
    let id = insert(&repo, "song.mp3", "fp1");
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO overrides (track_id, title, artist) VALUES (?1, 'T', 'A')",
            [id.0],
        )?;
        Ok(())
    })
    .unwrap();

    let row = repo.get(id).unwrap().unwrap();

    assert_eq!(row.override_title.as_deref(), Some("T"));
    assert_eq!(row.override_artist.as_deref(), Some("A"));
}

#[test]
fn update_file_stores_the_new_fingerprint() {
    let (_db, repo) = setup();
    let id = insert(&repo, "song.mp3", "old");

    repo.update_file(id, &entry("song.mp3", 500), "new", &metadata())
        .unwrap();
    mark_missing_at(&repo, id, NOW + 1);

    let found = repo.find_missing_by_fingerprint("new").unwrap();
    assert_eq!(found.iter().map(|r| r.id).collect::<Vec<_>>(), vec![id]);
    assert!(repo.find_missing_by_fingerprint("old").unwrap().is_empty());
}

#[test]
fn last_error_is_stored_and_cleared() {
    let (_db, repo) = setup();
    let id = insert(&repo, "a/song.mp3", "fp1");
    assert_eq!(repo.get(id).unwrap().unwrap().last_error, None);

    repo.set_last_error(id, Some("the file is damaged"))
        .unwrap();
    assert_eq!(
        repo.get(id).unwrap().unwrap().last_error.as_deref(),
        Some("the file is damaged")
    );

    repo.set_last_error(id, None).unwrap();
    assert_eq!(repo.get(id).unwrap().unwrap().last_error, None);
}

#[test]
fn update_file_clears_the_last_error_of_the_replaced_file() {
    let (_db, repo) = setup();
    let id = insert(&repo, "song.mp3", "old");
    repo.set_last_error(id, Some("the file is damaged"))
        .unwrap();

    repo.update_file(id, &entry("song.mp3", 500), "new", &metadata())
        .unwrap();

    assert_eq!(repo.get(id).unwrap().unwrap().last_error, None);
}

#[test]
fn play_count_counts_only_completed_plays() {
    let (db, repo) = setup();
    let id = insert(&repo, "a/song.mp3", "fp1");
    db.with_conn(|conn| {
        for completed in [true, false, true] {
            conn.execute(
                "INSERT INTO plays (track_id, played_at, completed) VALUES (?1, ?2, ?3)",
                rusqlite::params![id.0, NOW, completed],
            )?;
        }
        Ok(())
    })
    .unwrap();

    assert_eq!(repo.get(id).unwrap().unwrap().play_count, 2);
}

#[test]
fn has_play_is_true_for_any_play_completed_or_not() {
    let (db, repo) = setup();
    let unplayed = insert(&repo, "a/unplayed.mp3", "fp1");
    let skipped = insert(&repo, "a/skipped.mp3", "fp2");
    db.with_conn(|conn| {
        conn.execute(
            "INSERT INTO plays (track_id, played_at, completed) VALUES (?1, ?2, 0)",
            rusqlite::params![skipped.0, NOW],
        )?;
        Ok(())
    })
    .unwrap();

    assert!(!repo.get(unplayed).unwrap().unwrap().has_play);
    let row = repo.get(skipped).unwrap().unwrap();
    assert!(row.has_play);
    assert_eq!(row.play_count, 0);
}
