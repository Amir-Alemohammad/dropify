use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use dropify_lib::library::FolderWalker;
use dropify_lib::types::{AudioFormat, ScanLimits};

const LOWERED_MIN_BYTES: u64 = 1024;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/audio")
        .join(name)
}

fn copy_fixture(name: &str, dest: &Path) {
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    fs::copy(fixture(name), dest).unwrap();
}

fn walker(root: &Path) -> FolderWalker {
    let limits = ScanLimits {
        min_bytes: LOWERED_MIN_BYTES,
        ..ScanLimits::default()
    };
    FolderWalker::new(root, limits)
}

fn rel_paths(root: &Path) -> Vec<String> {
    let mut paths: Vec<String> = walker(root)
        .walk()
        .unwrap()
        .into_iter()
        .map(|e| e.rel_path)
        .collect();
    paths.sort();
    paths
}

#[test]
fn lists_supported_formats_and_skips_everything_else() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for name in [
        "tone-cbr.mp3",
        "tone.m4a",
        "tone.flac",
        "tone.ogg",
        "tone.wav",
    ] {
        copy_fixture(name, &root.join(name));
    }
    copy_fixture("tone-cbr.mp3", &root.join("TONE.MP3"));
    copy_fixture("tone-opus.ogg", &root.join("tone-opus.ogg"));
    copy_fixture("tone-cbr.mp3", &root.join(".hidden.mp3"));
    copy_fixture("tone-cbr.mp3", &root.join(".hidden-dir/inside.mp3"));
    fs::write(root.join("notes.txt"), vec![b'x'; 4096]).unwrap();
    fs::write(root.join("tiny.mp3"), b"tiny").unwrap();

    assert_eq!(
        rel_paths(root),
        [
            "TONE.MP3",
            "tone-cbr.mp3",
            "tone.flac",
            "tone.m4a",
            "tone.ogg",
            "tone.wav"
        ]
    );
}

#[test]
fn size_limit_applies_to_the_configured_minimum() {
    let dir = tempfile::tempdir().unwrap();
    copy_fixture("tone-cbr.mp3", &dir.path().join("big.mp3"));
    fs::write(dir.path().join("small.mp3"), vec![0u8; 100]).unwrap();

    assert_eq!(rel_paths(dir.path()), ["big.mp3"]);
    let default_limits = FolderWalker::new(dir.path(), ScanLimits::default());
    assert!(default_limits.walk().unwrap().is_empty());
}

#[test]
fn depth_two_is_listed_and_depth_three_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    copy_fixture("tone.wav", &root.join("top.wav"));
    copy_fixture("tone.wav", &root.join("a/one.wav"));
    copy_fixture("tone.wav", &root.join("a/b/two.wav"));
    copy_fixture("tone.wav", &root.join("a/b/c/three.wav"));

    assert_eq!(rel_paths(root), ["a/b/two.wav", "a/one.wav", "top.wav"]);
}

#[test]
fn entries_carry_size_format_and_modified_time() {
    let dir = tempfile::tempdir().unwrap();
    copy_fixture("tone.flac", &dir.path().join("sub/tone.flac"));
    let entries = walker(dir.path()).walk().unwrap();

    assert_eq!(entries.len(), 1);
    let entry = &entries[0];
    assert_eq!(entry.rel_path, "sub/tone.flac");
    assert_eq!(entry.abs_path, dir.path().join("sub/tone.flac"));
    assert_eq!(entry.format, AudioFormat::Flac);
    assert_eq!(
        entry.size,
        fs::metadata(fixture("tone.flac")).unwrap().len()
    );
    assert!(entry.modified_at > 0);
}

#[test]
fn symlink_outside_the_root_is_skipped_and_inside_is_listed_once() {
    let outside = tempfile::tempdir().unwrap();
    copy_fixture("tone.wav", &outside.path().join("outside.wav"));
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    copy_fixture("tone.wav", &root.join("real.wav"));
    symlink(outside.path(), root.join("escape")).unwrap();
    symlink(outside.path().join("outside.wav"), root.join("escape.wav")).unwrap();
    symlink(root.join("real.wav"), root.join("alias.wav")).unwrap();
    symlink(root, root.join("loop")).unwrap();

    assert_eq!(rel_paths(root), ["real.wav"]);
}

#[test]
fn real_path_wins_when_the_alias_sorts_after_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    copy_fixture("tone.wav", &root.join("a-real.wav"));
    symlink(root.join("a-real.wav"), root.join("z-alias.wav")).unwrap();

    assert_eq!(rel_paths(root), ["a-real.wav"]);
}

#[test]
fn alias_is_listed_when_its_target_is_out_of_reach() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    copy_fixture("tone.wav", &root.join("a/b/c/deep.wav"));
    symlink(root.join("a/b/c/deep.wav"), root.join("alias.wav")).unwrap();

    assert_eq!(rel_paths(root), ["alias.wav"]);
}

#[test]
fn directory_alias_listed_under_the_real_directory() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    copy_fixture("tone.wav", &root.join("real_dir/song.wav"));
    symlink(root.join("real_dir"), root.join("alias_dir")).unwrap();

    assert_eq!(rel_paths(root), ["real_dir/song.wav"]);
}

#[test]
fn missing_root_is_a_folder_error() {
    let dir = tempfile::tempdir().unwrap();
    let result = walker(&dir.path().join("nope")).walk();
    assert_eq!(result.unwrap_err().code(), "folder");
}

#[test]
fn walking_changes_nothing_under_the_root() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    copy_fixture("tone.wav", &root.join("a/tone.wav"));
    copy_fixture("tone-opus.ogg", &root.join("tone-opus.ogg"));
    let snapshot = || {
        let mut files: Vec<_> = walkdir::WalkDir::new(root)
            .into_iter()
            .map(|e| {
                let m = e.unwrap().metadata().unwrap();
                (m.len(), m.modified().unwrap())
            })
            .collect();
        files.sort();
        files
    };
    let before = snapshot();
    walker(root).walk().unwrap();
    assert_eq!(snapshot(), before);
}
