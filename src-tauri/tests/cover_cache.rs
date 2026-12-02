mod common;

use std::fs;

use common::fixture;
use dropify_lib::metadata::CoverCache;
use tempfile::TempDir;

const FINGERPRINT: &str = "0000000000001234-00000000000000000000000000abcdef";

fn jpeg_dimensions(path: &std::path::Path) -> (u32, u32) {
    let bytes = fs::read(path).unwrap();
    assert_eq!(&bytes[..3], &[0xFF, 0xD8, 0xFF], "not a JPEG");
    image::load_from_memory_with_format(&bytes, image::ImageFormat::Jpeg)
        .map(|img| (img.width(), img.height()))
        .unwrap()
}

#[test]
fn cover_is_cached_as_small_jpeg() {
    let dir = TempDir::new().unwrap();
    let cache = CoverCache::new(dir.path());
    let path = cache
        .ensure(FINGERPRINT, &fixture("cover.m4a"))
        .unwrap()
        .expect("cover.m4a has a picture");
    assert_eq!(path, cache.path_for(FINGERPRINT));
    assert_eq!(
        path.file_name().unwrap(),
        format!("{FINGERPRINT}.jpg").as_str()
    );
    let (w, h) = jpeg_dimensions(&path);
    assert!(w <= 256 && h <= 256 && w > 0 && h > 0);
    assert!(!path.with_extension("jpg.tmp").exists());
}

#[test]
fn second_call_does_not_rewrite_the_file() {
    let dir = TempDir::new().unwrap();
    let cache = CoverCache::new(dir.path());
    let path = cache
        .ensure(FINGERPRINT, &fixture("cover.m4a"))
        .unwrap()
        .unwrap();
    let before = fs::metadata(&path).unwrap().modified().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(30));
    let again = cache
        .ensure(FINGERPRINT, &fixture("cover.m4a"))
        .unwrap()
        .unwrap();
    assert_eq!(again, path);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), before);
}

#[test]
fn existing_cover_is_returned_without_reading_the_audio() {
    let dir = TempDir::new().unwrap();
    let cache = CoverCache::new(dir.path());
    cache.ensure(FINGERPRINT, &fixture("cover.m4a")).unwrap();
    let missing = dir.path().join("nope.m4a");
    assert!(cache.ensure(FINGERPRINT, &missing).unwrap().is_some());
}

#[test]
fn file_without_picture_returns_none_and_writes_nothing() {
    let dir = TempDir::new().unwrap();
    let cache = CoverCache::new(dir.path());
    assert!(cache
        .ensure(FINGERPRINT, &fixture("tone-cbr.mp3"))
        .unwrap()
        .is_none());
    assert!(!cache.path_for(FINGERPRINT).exists());
    assert!(fs::read_dir(dir.path()).unwrap().next().is_none());
}
