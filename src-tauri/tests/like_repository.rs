mod common;

use std::path::PathBuf;
use std::sync::Arc;

use common::fake_clock::FakeClock;
use dropify_lib::db::Database;
use dropify_lib::library::TrackRepository;
use dropify_lib::playlists::LikeRepository;
use dropify_lib::types::{AudioFormat, FileEntry, TrackId, TrackMetadata};

const NOW: i64 = 1_700_000_000;

struct Fixture {
    db: Arc<Database>,
    tracks: TrackRepository,
    clock: Arc<FakeClock>,
    likes: LikeRepository,
}

fn setup() -> Fixture {
    let db = Arc::new(Database::open_in_memory().unwrap());
    let clock = Arc::new(FakeClock::new(NOW));
    Fixture {
        tracks: TrackRepository::new(db.clone()),
        likes: LikeRepository::new(db.clone(), clock.clone()),
        db,
        clock,
    }
}

fn insert(tracks: &TrackRepository, rel_path: &str) -> TrackId {
    let entry = FileEntry {
        rel_path: rel_path.to_owned(),
        abs_path: PathBuf::from("/music").join(rel_path),
        size: 1,
        modified_at: 1,
        format: AudioFormat::Mp3,
    };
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
    tracks.insert(&entry, rel_path, &metadata, NOW).unwrap()
}

#[test]
fn toggling_twice_likes_then_unlikes() {
    let f = setup();
    let id = insert(&f.tracks, "a.mp3");

    assert!(!f.likes.is_liked(id).unwrap());
    assert!(f.likes.toggle(id).unwrap());
    assert!(f.likes.is_liked(id).unwrap());
    assert!(!f.likes.toggle(id).unwrap());
    assert!(!f.likes.is_liked(id).unwrap());
}

#[test]
fn the_track_row_carries_the_like_time() {
    let f = setup();
    let id = insert(&f.tracks, "a.mp3");
    assert_eq!(f.tracks.get(id).unwrap().unwrap().liked_at, None);

    f.likes.toggle(id).unwrap();

    assert_eq!(f.tracks.get(id).unwrap().unwrap().liked_at, Some(NOW));
    assert_eq!(f.tracks.list_present().unwrap()[0].liked_at, Some(NOW));
}

#[test]
fn liked_ids_come_newest_first() {
    let f = setup();
    let a = insert(&f.tracks, "a.mp3");
    let b = insert(&f.tracks, "b.mp3");
    let c = insert(&f.tracks, "c.mp3");

    f.likes.toggle(b).unwrap();
    f.clock.advance_days(1);
    f.likes.toggle(c).unwrap();
    f.clock.advance_days(1);
    f.likes.toggle(a).unwrap();

    assert_eq!(f.likes.liked_ids_newest_first().unwrap(), vec![a, c, b]);
}

#[test]
fn a_missing_track_keeps_its_like() {
    let f = setup();
    let id = insert(&f.tracks, "a.mp3");
    f.likes.toggle(id).unwrap();

    f.tracks.mark_missing(&[id], NOW + 10).unwrap();

    assert!(f.likes.is_liked(id).unwrap());
    assert_eq!(f.likes.liked_ids_newest_first().unwrap(), vec![id]);
}

#[test]
fn deleting_a_track_row_removes_its_like() {
    let f = setup();
    let id = insert(&f.tracks, "a.mp3");
    f.likes.toggle(id).unwrap();

    f.db.with_conn(|conn| {
        conn.execute("DELETE FROM tracks WHERE id = ?1", [id.0])?;
        Ok(())
    })
    .unwrap();

    assert!(f.likes.liked_ids_newest_first().unwrap().is_empty());
}
