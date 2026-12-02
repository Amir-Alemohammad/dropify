mod common;

use std::fs;

use common::embedded_picture::{embed_picture, garbage_picture, png_bytes};
use common::{copy_fixture, fixture};
use dropify_lib::errors::AppError;
use dropify_lib::metadata::CoverCache;
use image::Rgba;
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
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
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

/// A temp copy of an audio file without a picture, carrying `picture` as its cover.
fn track_with_picture(dir: &TempDir, picture: Vec<u8>) -> std::path::PathBuf {
    let path = dir.path().join("src/track.mp3");
    copy_fixture("tone-cbr.mp3", &path);
    embed_picture(&path, picture);
    path
}

fn cover_dimensions(source: Vec<u8>) -> (u32, u32) {
    let dir = TempDir::new().unwrap();
    let track = track_with_picture(&dir, source);
    let cache = CoverCache::new(&dir.path().join("cache"));
    let cover = cache.ensure(FINGERPRINT, &track).unwrap().unwrap();
    jpeg_dimensions(&cover)
}

#[test]
fn corrupt_picture_returns_none_and_leaves_no_files() {
    let dir = TempDir::new().unwrap();
    let track = track_with_picture(&dir, garbage_picture());
    let cache_dir = dir.path().join("cache");
    let cache = CoverCache::new(&cache_dir);
    assert!(cache.ensure(FINGERPRINT, &track).unwrap().is_none());
    assert!(!cache.path_for(FINGERPRINT).exists());
    let leftovers = fs::read_dir(cache_dir.join("covers"))
        .map(|entries| entries.count())
        .unwrap_or(0);
    assert_eq!(leftovers, 0);
}

#[test]
fn unsafe_fingerprints_are_rejected() {
    let dir = TempDir::new().unwrap();
    let cache = CoverCache::new(dir.path());
    for bad in ["../x", "/abs", "a.b", "", "ABC", "a/b"] {
        let result = cache.ensure(bad, &fixture("cover.m4a"));
        assert!(matches!(result, Err(AppError::InvalidInput(_))), "{bad}");
        assert!(cache.existing(bad).is_none(), "{bad}");
    }
    assert!(fs::read_dir(dir.path()).unwrap().next().is_none());
}

#[test]
fn small_pictures_are_never_upscaled() {
    let small = png_bytes(100, 60, Rgba([200, 30, 30, 255]));
    assert_eq!(cover_dimensions(small), (100, 60));
    let exact = png_bytes(256, 256, Rgba([200, 30, 30, 255]));
    assert_eq!(cover_dimensions(exact), (256, 256));
}

#[test]
fn large_pictures_are_downscaled_to_a_256_long_side() {
    let wide = png_bytes(1024, 512, Rgba([30, 200, 30, 255]));
    assert_eq!(cover_dimensions(wide), (256, 128));
    let tall = png_bytes(300, 900, Rgba([30, 200, 30, 255]));
    assert_eq!(cover_dimensions(tall), (85, 256));
}

#[test]
fn transparent_pixels_become_the_dark_background() {
    let dir = TempDir::new().unwrap();
    let track = track_with_picture(&dir, png_bytes(16, 16, Rgba([255, 255, 255, 0])));
    let cache = CoverCache::new(&dir.path().join("cache"));
    let cover = cache.ensure(FINGERPRINT, &track).unwrap().unwrap();
    let pixel = image::open(cover).unwrap().to_rgb8().get_pixel(8, 8).0;
    assert!(pixel.iter().all(|&c| (14..=34).contains(&c)), "{pixel:?}");
}
