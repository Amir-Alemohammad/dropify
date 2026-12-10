mod common;

use std::fs;
use std::time::Duration;

use common::copy_fixture;
use dropify_lib::library::NewTrackIds;
use dropify_lib::types::{AudioFormat, NameSource, ScanLimits, Track, TrackId};
use dropify_lib::watcher::{FolderSnapshot, WatchFailure};
use tempfile::TempDir;

fn track(id: i64, first_seen_at: i64) -> Track {
    Track {
        id: TrackId(id),
        rel_path: format!("{id}.mp3"),
        file_name: format!("{id}.mp3"),
        format: AudioFormat::Mp3,
        duration_ms: 1000,
        title: None,
        title_source: NameSource::FileName,
        artist: None,
        artist_source: NameSource::FileName,
        album: None,
        cover_path: None,
        first_seen_at,
        is_new: false,
        needs_tags: false,
        liked: false,
        liked_at: None,
        play_count: 0,
        last_error: None,
    }
}

fn limits() -> ScanLimits {
    ScanLimits {
        min_bytes: 1,
        ..ScanLimits::default()
    }
}

#[test]
fn watch_limit_errors_are_told_apart_from_a_missing_folder() {
    let limit = notify::Error::new(notify::ErrorKind::MaxFilesWatch);
    let enospc = notify::Error::io(std::io::Error::from_raw_os_error(28));
    let missing = notify::Error::path_not_found();
    assert_eq!(WatchFailure::from(limit), WatchFailure::InotifyLimit);
    assert_eq!(WatchFailure::from(enospc), WatchFailure::InotifyLimit);
    assert_eq!(WatchFailure::from(missing), WatchFailure::FolderMissing);
    assert!(WatchFailure::InotifyLimit
        .message()
        .contains("fs.inotify.max_user_watches"));
}

#[test]
fn only_tracks_new_to_the_library_and_first_seen_in_the_scan_count_as_added() {
    let before = [track(1, 100), track(2, 100)];
    // 2 stays; 3 is new; 4 came back (restored or renamed) with an older first_seen_at.
    let after = [track(1, 100), track(2, 100), track(3, 205), track(4, 50)];
    assert_eq!(NewTrackIds::between(&before, &after, 200), vec![TrackId(3)]);
}

#[test]
fn a_snapshot_reports_new_changed_and_vanished_files() {
    let dir = TempDir::new().unwrap();
    copy_fixture("tone-cbr.mp3", &dir.path().join("a.mp3"));
    let first = FolderSnapshot::take(dir.path(), limits()).unwrap();
    assert_eq!(first.modified_within(Duration::from_secs(60)).len(), 1);

    let unchanged = FolderSnapshot::take(dir.path(), limits()).unwrap();
    assert_eq!(unchanged.changes_since(&first), Default::default());

    copy_fixture("tone.flac", &dir.path().join("b.flac"));
    fs::write(dir.path().join("a.mp3"), b"longer content than before").unwrap();
    let second = FolderSnapshot::take(dir.path(), limits()).unwrap();
    let mut changed = second.changes_since(&first).appeared_or_changed;
    changed.sort();
    assert_eq!(
        changed,
        vec![dir.path().join("a.mp3"), dir.path().join("b.flac")]
    );

    fs::remove_file(dir.path().join("a.mp3")).unwrap();
    let third = FolderSnapshot::take(dir.path(), limits()).unwrap();
    assert!(third.changes_since(&second).any_vanished);
}
