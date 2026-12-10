use std::fs;
use std::path::PathBuf;

const DEFAULT_LIMIT: u64 = 100 * 1024;
const VBR_LIMIT: u64 = 1024 * 1024;
const TRUNCATED_SIZE: u64 = 10 * 1024;

const FIXTURES: &[(&str, u64)] = &[
    ("tone-cbr.mp3", DEFAULT_LIMIT),
    ("tone-vbr.mp3", VBR_LIMIT),
    ("tone-vbr-noxing.mp3", DEFAULT_LIMIT),
    ("tone.m4a", DEFAULT_LIMIT),
    ("tone.flac", DEFAULT_LIMIT),
    ("tone.ogg", DEFAULT_LIMIT),
    ("tone.wav", DEFAULT_LIMIT),
    ("tone-opus.ogg", DEFAULT_LIMIT),
    ("tagged.mp3", DEFAULT_LIMIT),
    ("junk-title.mp3", DEFAULT_LIMIT),
    ("cover.m4a", DEFAULT_LIMIT),
    ("truncated.mp3", DEFAULT_LIMIT),
    ("named/1779036482_Kavian - Lantern.mp3", DEFAULT_LIMIT),
];

fn fixture_size(relative: &str) -> u64 {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/audio")
        .join(relative);
    fs::metadata(&path)
        .unwrap_or_else(|e| panic!("{} is missing: {e}", path.display()))
        .len()
}

#[test]
fn every_fixture_exists_and_is_within_its_size_limit() {
    for (name, limit) in FIXTURES {
        let size = fixture_size(name);
        assert!(size > 0, "{name} is empty");
        assert!(size < *limit, "{name} is {size} bytes, limit {limit}");
    }
}

#[test]
fn truncated_fixture_is_exactly_ten_kilobytes() {
    assert_eq!(fixture_size("truncated.mp3"), TRUNCATED_SIZE);
}
