use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use dropify_lib::desktop::{FileUri, LaunchPaths, OpenFileHandler, PendingNotice};
use dropify_lib::types::{
    AudioFormat, ContextKind, NameSource, OpenAction, OpenRefusal, PlayContext, Track, TrackId,
};
use tempfile::TempDir;

fn touch(folder: &Path, rel_path: &str) -> PathBuf {
    let path = folder.join(rel_path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"x").unwrap();
    path
}

fn track(id: i64, rel_path: &str, first_seen_at: i64) -> Track {
    Track {
        id: TrackId(id),
        rel_path: rel_path.to_owned(),
        file_name: rel_path.rsplit('/').next().unwrap().to_owned(),
        format: AudioFormat::Mp3,
        duration_ms: 1_000,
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

fn folder_context(label: &str, ids: &[i64]) -> PlayContext {
    PlayContext {
        kind: ContextKind::All,
        label: label.to_owned(),
        track_ids: ids.iter().map(|id| TrackId(*id)).collect(),
    }
}

fn library() -> Vec<Track> {
    vec![
        track(1, "rock/a.mp3", 100),
        track(2, "rock/b.mp3", 300),
        track(3, "jazz/c.mp3", 200),
        track(4, "rock/d.mp3", 200),
        track(5, "top.mp3", 50),
    ]
}

#[test]
fn file_inside_the_watched_folder_plays_in_its_own_folder_newest_first() {
    let dir = TempDir::new().unwrap();
    let file = touch(dir.path(), "rock/a.mp3");

    let action = OpenFileHandler::resolve(&[file], dir.path(), &library());

    assert_eq!(
        action,
        OpenAction::PlayInFolder {
            context: folder_context("rock", &[2, 4, 1]),
            start: TrackId(1),
        }
    );
}

#[test]
fn file_directly_in_the_watched_folder_uses_the_top_level_tracks_labelled_by_the_folder() {
    let dir = TempDir::new().unwrap();
    let folder_name = dir
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let file = touch(dir.path(), "top.mp3");

    let action = OpenFileHandler::resolve(&[file], dir.path(), &library());

    assert_eq!(
        action,
        OpenAction::PlayInFolder {
            context: folder_context(&folder_name, &[5]),
            start: TrackId(5),
        }
    );
}

#[test]
fn file_outside_the_watched_folder_plays_alone() {
    let watched = TempDir::new().unwrap();
    let elsewhere = TempDir::new().unwrap();
    let file = touch(elsewhere.path(), "rock/a.mp3");

    let action = OpenFileHandler::resolve(std::slice::from_ref(&file), watched.path(), &library());

    assert_eq!(action, OpenAction::PlayExternal { path: file });
}

#[test]
fn file_inside_the_folder_but_not_in_the_library_plays_alone() {
    let dir = TempDir::new().unwrap();
    let file = touch(dir.path(), "rock/new.mp3");

    let action = OpenFileHandler::resolve(std::slice::from_ref(&file), dir.path(), &library());

    assert_eq!(action, OpenAction::PlayExternal { path: file });
}

#[test]
fn unsupported_files_are_refused_as_unsupported() {
    let dir = TempDir::new().unwrap();
    let text = touch(dir.path(), "rock/notes.txt");

    let action = OpenFileHandler::resolve(&[text], dir.path(), &library());

    assert_eq!(action, OpenAction::Ignore(OpenRefusal::Unsupported));
}

#[test]
fn a_supported_name_that_does_not_exist_is_refused_as_missing() {
    let dir = TempDir::new().unwrap();
    let text = touch(dir.path(), "rock/notes.txt");
    let missing = dir.path().join("rock/gone.mp3");

    let action = OpenFileHandler::resolve(&[text, missing], dir.path(), &library());

    assert_eq!(action, OpenAction::Ignore(OpenRefusal::Missing));
}

#[test]
fn the_first_supported_file_wins() {
    let dir = TempDir::new().unwrap();
    let text = touch(dir.path(), "notes.txt");
    let first = touch(dir.path(), "rock/b.mp3");
    let second = touch(dir.path(), "rock/a.mp3");

    let action = OpenFileHandler::resolve(&[text, first, second], dir.path(), &library());

    assert!(matches!(
        action,
        OpenAction::PlayInFolder {
            start: TrackId(2),
            ..
        }
    ));
}

#[test]
fn persian_file_names_are_opened() {
    let dir = TempDir::new().unwrap();
    let file = touch(dir.path(), "فارسی/آهنگ.mp3");
    let tracks = vec![track(7, "فارسی/آهنگ.mp3", 10)];

    let action = OpenFileHandler::resolve(&[file], dir.path(), &tracks);

    assert_eq!(
        action,
        OpenAction::PlayInFolder {
            context: folder_context("فارسی", &[7]),
            start: TrackId(7),
        }
    );
}

#[test]
fn file_uris_decode_to_the_same_path() {
    let dir = TempDir::new().unwrap();
    let file = touch(dir.path(), "فارسی/آهنگ 1.mp3");
    let uri = FileUri::from_path(&file);

    let paths = LaunchPaths::from_args(&["dropify".into(), uri.into()], Path::new("/"));

    assert_eq!(paths, vec![file]);
}

#[test]
fn file_uri_with_localhost_host_decodes_and_other_schemes_do_not() {
    assert_eq!(
        FileUri::to_path("file://localhost/home/a%20b.mp3".as_ref()),
        Some(PathBuf::from("/home/a b.mp3"))
    );
    assert_eq!(FileUri::to_path("https://example.com/a.mp3".as_ref()), None);
    assert_eq!(FileUri::to_path("file://remote/a.mp3".as_ref()), None);
}

#[test]
fn relative_paths_resolve_against_the_working_directory() {
    let dir = TempDir::new().unwrap();
    touch(dir.path(), "rock/a.mp3");
    let args = ["dropify", "rock/a.mp3"].map(OsString::from);

    let paths = LaunchPaths::from_args(&args, dir.path());
    let action = OpenFileHandler::resolve(&paths, dir.path(), &library());

    assert!(matches!(
        action,
        OpenAction::PlayInFolder {
            start: TrackId(1),
            ..
        }
    ));
}

#[test]
fn flags_and_the_program_name_are_not_files() {
    let args = ["/usr/bin/dropify", "--flag", "-x", "/a.mp3"].map(OsString::from);

    let paths = LaunchPaths::from_args(&args, Path::new("/cwd"));

    assert_eq!(paths, vec![PathBuf::from("/a.mp3")]);
}

#[test]
fn arguments_that_are_not_utf8_are_kept_as_they_are() {
    let name = OsString::from_vec(b"/music/\xff\xfe.mp3".to_vec());
    let args = [OsString::from("dropify"), name.clone()];

    let paths = LaunchPaths::from_args(&args, Path::new("/cwd"));

    assert_eq!(paths, vec![PathBuf::from(name)]);
}

#[test]
fn file_uri_with_mixed_case_escapes_and_a_path_outside_the_working_directory() {
    let args = ["dropify", "file:///other/%d8%A2%D9%87.mp3"].map(OsString::from);

    let paths = LaunchPaths::from_args(&args, Path::new("/cwd"));

    assert_eq!(paths, vec![PathBuf::from("/other/آه.mp3")]);
}

#[test]
fn a_pending_notice_is_taken_once_and_a_newer_one_replaces_it() {
    let notice = PendingNotice::default();
    assert_eq!(notice.take(), None);

    notice.set("first".to_owned());
    notice.set("second".to_owned());

    assert_eq!(notice.take(), Some("second".to_owned()));
    assert_eq!(notice.take(), None);
}
