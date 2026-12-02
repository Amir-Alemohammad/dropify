mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::copy_fixture;
use dropify_lib::constants::limits::FINGERPRINT_CHUNK;
use dropify_lib::errors::AppError;
use dropify_lib::library::Fingerprinter;
use tempfile::TempDir;

/// Copies `tone-vbr.mp3` (about 150 KB, more than two chunks) into `dir` under `name`.
fn large_copy(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    copy_fixture("tone-vbr.mp3", &path);
    assert!(fs::metadata(&path).unwrap().len() as usize > 2 * FINGERPRINT_CHUNK);
    path
}

fn flip_byte(path: &Path, offset: usize) {
    let mut bytes = fs::read(path).unwrap();
    bytes[offset] ^= 0xFF;
    fs::write(path, bytes).unwrap();
}

fn fingerprint(path: &Path) -> String {
    Fingerprinter::fingerprint(path).unwrap()
}

#[test]
fn same_content_under_two_names_matches() {
    let dir = TempDir::new().unwrap();
    let a = large_copy(dir.path(), "a.mp3");
    let b = large_copy(dir.path(), "sub/renamed.mp3");
    assert_eq!(fingerprint(&a), fingerprint(&b));
}

#[test]
fn format_is_size_dash_hash_in_lowercase_hex() {
    let dir = TempDir::new().unwrap();
    let path = large_copy(dir.path(), "a.mp3");
    let value = fingerprint(&path);
    let (size, hash) = value.split_once('-').unwrap();
    assert_eq!(size.len(), 16);
    assert_eq!(hash.len(), 32);
    assert_eq!(u64::from_str_radix(size, 16).unwrap(), 149_937);
    assert!(value
        .chars()
        .all(|c| c == '-' || c.is_ascii_digit() || ('a'..='f').contains(&c)));
}

#[test]
fn byte_changed_in_last_chunk_changes_it() {
    let dir = TempDir::new().unwrap();
    let original = large_copy(dir.path(), "a.mp3");
    let changed = large_copy(dir.path(), "b.mp3");
    let len = fs::metadata(&changed).unwrap().len() as usize;
    flip_byte(&changed, len - FINGERPRINT_CHUNK / 2);
    assert_ne!(fingerprint(&original), fingerprint(&changed));
}

#[test]
fn byte_changed_in_first_chunk_changes_it() {
    let dir = TempDir::new().unwrap();
    let original = large_copy(dir.path(), "a.mp3");
    let changed = large_copy(dir.path(), "b.mp3");
    flip_byte(&changed, FINGERPRINT_CHUNK / 2);
    assert_ne!(fingerprint(&original), fingerprint(&changed));
}

#[test]
fn byte_changed_in_the_middle_is_not_seen() {
    // Documents the design: only the first and last chunk are hashed, for speed.
    let dir = TempDir::new().unwrap();
    let original = large_copy(dir.path(), "a.mp3");
    let changed = large_copy(dir.path(), "b.mp3");
    let len = fs::metadata(&changed).unwrap().len() as usize;
    assert!(len / 2 >= FINGERPRINT_CHUNK && len / 2 < len - FINGERPRINT_CHUNK);
    flip_byte(&changed, len / 2);
    assert_eq!(fingerprint(&original), fingerprint(&changed));
}

#[test]
fn different_fixtures_differ() {
    let dir = TempDir::new().unwrap();
    let a = dir.path().join("a.mp3");
    let b = dir.path().join("b.mp3");
    copy_fixture("tone-cbr.mp3", &a);
    copy_fixture("tagged.mp3", &b);
    assert_ne!(fingerprint(&a), fingerprint(&b));
}

#[test]
fn size_change_alone_changes_it() {
    let dir = TempDir::new().unwrap();
    let original = large_copy(dir.path(), "a.mp3");
    let longer = large_copy(dir.path(), "b.mp3");
    // Inserting a byte in the middle keeps both chunks' content identical.
    let mut bytes = fs::read(&longer).unwrap();
    bytes.insert(bytes.len() / 2, 0);
    fs::write(&longer, bytes).unwrap();
    assert_ne!(fingerprint(&original), fingerprint(&longer));
}

#[test]
fn small_file_is_hashed_whole_without_double_counting() {
    let dir = TempDir::new().unwrap();
    let a = dir.path().join("a.mp3");
    let b = dir.path().join("b.mp3");
    copy_fixture("tone-cbr.mp3", &a);
    copy_fixture("tone-cbr.mp3", &b);
    flip_byte(&b, 100);
    assert_ne!(fingerprint(&a), fingerprint(&b));
}

#[test]
fn missing_file_is_an_io_error() {
    let dir = TempDir::new().unwrap();
    let result = Fingerprinter::fingerprint(&dir.path().join("nope.mp3"));
    assert!(matches!(result, Err(AppError::Io(_))));
}
