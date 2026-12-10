mod common;

use common::{copy_fixture, fixture};
use dropify_lib::errors::AppError;
use dropify_lib::library::TrackMetadataSource;
use dropify_lib::metadata::{DurationProbe, KnownArtists, TagReader};
use dropify_lib::types::TrackMetadata;
use std::path::Path;
use std::sync::Arc;

const ID3_HEADER_LEN: usize = 10;

fn reader() -> TagReader {
    TagReader::new(Arc::new(KnownArtists::new(Vec::new())))
}

fn read_fixture(name: &str) -> Result<TrackMetadata, AppError> {
    let dir = tempfile::tempdir().unwrap();
    let file_name = Path::new(name).file_name().unwrap().to_str().unwrap();
    let copy = dir.path().join(file_name);
    copy_fixture(name, &copy);
    reader().read(&copy, file_name)
}

fn assert_duration(name: &str, expected_ms: u64) {
    let meta = read_fixture(name).unwrap();
    assert!(
        meta.duration_ms.abs_diff(expected_ms) <= 100,
        "{name}: {} ms, expected {expected_ms} ms",
        meta.duration_ms
    );
}

fn synchsafe(size: usize) -> [u8; 4] {
    [
        (size >> 21 & 0x7f) as u8,
        (size >> 14 & 0x7f) as u8,
        (size >> 7 & 0x7f) as u8,
        (size & 0x7f) as u8,
    ]
}

/// One ID3v2 text frame: `id`, encoding byte, raw text bytes.
fn text_frame(id: &str, version: u8, encoding: u8, text: &[u8], out: &mut Vec<u8>) {
    let size = text.len() + 1;
    out.extend_from_slice(id.as_bytes());
    if version == 4 {
        out.extend_from_slice(&synchsafe(size));
    } else {
        out.extend_from_slice(&(size as u32).to_be_bytes());
    }
    out.extend_from_slice(&[0, 0, encoding]);
    out.extend_from_slice(text);
}

/// Copy of `tone-cbr.mp3` whose ID3v2 tag holds exactly `frames`.
fn mp3_with_tag(dir: &Path, version: u8, frames: &[u8]) -> std::path::PathBuf {
    let original = std::fs::read(fixture("tone-cbr.mp3")).unwrap();
    let old_len = original[6..10]
        .iter()
        .fold(0usize, |acc, b| (acc << 7) | *b as usize);
    let mut bytes = vec![b'I', b'D', b'3', version, 0, 0];
    bytes.extend_from_slice(&synchsafe(frames.len()));
    bytes.extend_from_slice(frames);
    bytes.extend_from_slice(&original[ID3_HEADER_LEN + old_len..]);
    let path = dir.join("encoded.mp3");
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn tags_win_over_the_file_name() {
    let meta = read_fixture("tagged.mp3").unwrap();
    assert_eq!(meta.title.as_deref(), Some("Nightfall"));
    assert_eq!(meta.artist.as_deref(), Some("Sara Vahdat"));
}

#[test]
fn junk_title_is_dropped_and_the_guess_is_kept() {
    let meta = read_fixture("junk-title.mp3").unwrap();
    assert_eq!(meta.title, None);
    assert!(meta.guessed_title.is_some());
}

#[test]
fn untagged_file_gets_the_guessed_name() {
    let meta = read_fixture("named/1779036482_Kavian - Lantern.mp3").unwrap();
    assert_eq!(meta.title, None);
    assert_eq!(meta.artist, None);
    assert_eq!(meta.guessed_artist.as_deref(), Some("Kavian"));
    assert_eq!(meta.guessed_title.as_deref(), Some("Lantern"));
}

#[test]
fn guesses_are_filled_even_when_tags_exist() {
    let meta = read_fixture("tagged.mp3").unwrap();
    assert_eq!(meta.guessed_title.as_deref(), Some("tagged"));
}

#[test]
fn duration_of_cbr_mp3() {
    assert_duration("tone-cbr.mp3", 3_000);
}

#[test]
fn duration_of_vbr_mp3_is_150_seconds() {
    assert_duration("tone-vbr.mp3", 150_000);
}

#[test]
fn duration_of_other_formats() {
    for name in ["tone.m4a", "tone.flac", "tone.ogg", "tone.wav", "cover.m4a"] {
        assert_duration(name, 3_000);
    }
}

#[test]
fn bitrate_is_read_from_properties() {
    assert!(read_fixture("tone-cbr.mp3").unwrap().bitrate.is_some());
}

#[test]
fn cover_is_detected() {
    assert!(read_fixture("cover.m4a").unwrap().has_cover);
    assert!(!read_fixture("tone-cbr.mp3").unwrap().has_cover);
}

#[test]
fn truncated_file_reads_with_its_declared_duration() {
    match read_fixture("truncated.mp3") {
        Ok(meta) => assert!(
            meta.duration_ms.abs_diff(3_030) <= 100,
            "{} ms",
            meta.duration_ms
        ),
        Err(other) => panic!("expected Ok, got {other}"),
    }
}

#[test]
fn missing_file_is_an_io_or_decode_error() {
    let result = reader().read(Path::new("/nonexistent/none.mp3"), "none.mp3");
    assert!(matches!(
        result,
        Err(AppError::Io(_)) | Err(AppError::Decode(_))
    ));
}

#[test]
fn garbage_file_is_a_decode_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("garbage.mp3");
    std::fs::write(&path, vec![0x42u8; 4096]).unwrap();
    let result = reader().read(&path, "garbage.mp3");
    assert!(matches!(result, Err(AppError::Decode(_))));
}

#[test]
fn latin1_id3v23_text_is_decoded() {
    let dir = tempfile::tempdir().unwrap();
    let mut frames = Vec::new();
    text_frame("TIT2", 3, 0, b"Caf\xE9 del Mar", &mut frames);
    text_frame("TPE1", 3, 0, b"Jos\xE9", &mut frames);
    let path = mp3_with_tag(dir.path(), 3, &frames);
    let meta = reader().read(&path, "encoded.mp3").unwrap();
    assert_eq!(meta.title.as_deref(), Some("Café del Mar"));
    assert_eq!(meta.artist.as_deref(), Some("José"));
}

#[test]
fn undecodable_tag_text_is_treated_as_missing() {
    let dir = tempfile::tempdir().unwrap();
    let mut frames = Vec::new();
    text_frame("TIT2", 4, 3, b"Bad \xFF\xFE title", &mut frames);
    text_frame("TPE1", 4, 3, b"Good Artist", &mut frames);
    let path = mp3_with_tag(dir.path(), 4, &frames);
    let meta = reader().read(&path, "encoded.mp3").unwrap();
    assert_eq!(meta.title, None);
    assert_eq!(meta.artist, None);
    assert!(meta.duration_ms.abs_diff(3_000) <= 100);
}

#[test]
fn duration_probe_reads_every_format_and_rejects_garbage() {
    for name in [
        "tone-cbr.mp3",
        "tone.m4a",
        "tone.flac",
        "tone.ogg",
        "tone.wav",
    ] {
        let ms = DurationProbe::probe(&fixture(name)).expect(name);
        assert!(ms.abs_diff(3_000) <= 100, "{name}: {ms} ms");
    }
    let vbr = DurationProbe::probe(&fixture("tone-vbr.mp3")).unwrap();
    assert!(vbr.abs_diff(150_000) <= 100, "vbr: {vbr} ms");
    assert!(DurationProbe::probe(&fixture("truncated.mp3")).is_some());
    let dir = tempfile::tempdir().unwrap();
    let junk = dir.path().join("junk.mp3");
    std::fs::write(&junk, vec![0x42u8; 4096]).unwrap();
    assert_eq!(DurationProbe::probe(&junk), None);
}

fn cp1256(text: &str) -> Vec<u8> {
    let (bytes, _, failed) = encoding_rs::WINDOWS_1256.encode(text);
    assert!(!failed);
    bytes.into_owned()
}

fn id3v1_tag(title: &[u8], artist: &[u8]) -> Vec<u8> {
    let mut tag = vec![0u8; 128];
    tag[..3].copy_from_slice(b"TAG");
    tag[3..3 + title.len()].copy_from_slice(title);
    tag[33..33 + artist.len()].copy_from_slice(artist);
    tag[127] = 255;
    tag
}

fn append(path: &Path, bytes: &[u8]) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new().append(true).open(path).unwrap();
    file.write_all(bytes).unwrap();
}

#[test]
fn cp1256_bytes_in_a_latin1_id3v23_frame_are_repaired() {
    let dir = tempfile::tempdir().unwrap();
    let mut frames = Vec::new();
    text_frame("TIT2", 3, 0, &cp1256("نيما رحيم"), &mut frames);
    text_frame("TPE1", 3, 0, b"Caf\xE9", &mut frames);
    let path = mp3_with_tag(dir.path(), 3, &frames);
    let meta = reader().read(&path, "encoded.mp3").unwrap();
    assert_eq!(meta.title.as_deref(), Some("نیما رحیم"));
    assert_eq!(meta.artist.as_deref(), Some("Café"));
}

#[test]
fn cp1256_bytes_in_an_id3v1_tag_are_repaired() {
    let dir = tempfile::tempdir().unwrap();
    let path = mp3_with_tag(dir.path(), 3, &[]);
    append(&path, &id3v1_tag(&cp1256("نيما"), &cp1256("رحيم")));
    let meta = reader().read(&path, "encoded.mp3").unwrap();
    assert_eq!(meta.title.as_deref(), Some("نیما"));
    assert_eq!(meta.artist.as_deref(), Some("رحیم"));
}

#[test]
fn missing_fields_come_from_the_other_tag() {
    let dir = tempfile::tempdir().unwrap();
    let mut frames = Vec::new();
    text_frame("TIT2", 3, 0, b"From V2", &mut frames);
    let path = mp3_with_tag(dir.path(), 3, &frames);
    append(&path, &id3v1_tag(b"From V1", b"Artist V1"));
    let meta = reader().read(&path, "encoded.mp3").unwrap();
    assert_eq!(meta.title.as_deref(), Some("From V2"));
    assert_eq!(meta.artist.as_deref(), Some("Artist V1"));
}

#[test]
fn real_latin1_names_are_not_repaired() {
    let names: [(&str, &[u8]); 5] = [
        ("Mötley Crüe", b"M\xF6tley Cr\xFCe"),
        ("Sigur Rós", b"Sigur R\xF3s"),
        ("Björk", b"Bj\xF6rk"),
        ("Ñandú", b"\xD1and\xFA"),
        ("Ça va", b"\xC7a va"),
    ];
    for (expected, bytes) in names {
        let dir = tempfile::tempdir().unwrap();
        let mut frames = Vec::new();
        text_frame("TIT2", 3, 0, bytes, &mut frames);
        let path = mp3_with_tag(dir.path(), 3, &frames);
        let meta = reader().read(&path, "encoded.mp3").unwrap();
        assert_eq!(meta.title.as_deref(), Some(expected));
    }
}
