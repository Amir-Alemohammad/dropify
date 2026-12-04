mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::copy_fixture;
use dropify_lib::errors::AppError;
use dropify_lib::metadata::{DurationProbe, ReadBackVerifier, TagWriter, WriteVerifier};
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::tag::Accessor;
use tempfile::TempDir;

const READ_ONLY_MESSAGE: &str =
    "Couldn't save into the file: it is read-only. Your change is saved in Dropify.";

struct Sandbox {
    dir: TempDir,
}

impl Sandbox {
    fn new() -> Self {
        Self {
            dir: TempDir::new().unwrap(),
        }
    }

    fn music(&self, fixture: &str) -> PathBuf {
        let path = self.dir.path().join(fixture);
        copy_fixture(fixture, &path);
        path
    }

    fn backups(&self) -> PathBuf {
        self.dir.path().join("backups")
    }

    fn writer(&self) -> TagWriter {
        TagWriter::new(self.backups())
    }

    fn backup_count(&self) -> usize {
        fs::read_dir(self.backups()).map_or(0, Iterator::count)
    }
}

struct Tags {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
}

fn tags_of(path: &Path) -> Tags {
    let tagged = lofty::read_from_path(path).unwrap();
    let tag = tagged.primary_tag().expect("primary tag");
    Tags {
        title: tag.title().map(|v| v.into_owned()),
        artist: tag.artist().map(|v| v.into_owned()),
        album: tag.album().map(|v| v.into_owned()),
    }
}

/// Adds an album to the file, which the fixture lacks.
fn add_album(path: &Path, album: &str) {
    let mut tagged = lofty::read_from_path(path).unwrap();
    tagged
        .primary_tag_mut()
        .unwrap()
        .set_album(album.to_owned());
    tagged.save_to_path(path, WriteOptions::default()).unwrap();
}

/// Bytes after the ID3v2 header and its frames: the audio.
fn mp3_audio(path: &Path) -> Vec<u8> {
    let bytes = fs::read(path).unwrap();
    assert_eq!(&bytes[..3], b"ID3");
    let size = bytes[6..10]
        .iter()
        .fold(0usize, |acc, b| (acc << 7) | usize::from(*b & 0x7f));
    bytes[10 + size..].to_vec()
}

/// Corrupts the file, then runs the real check: a re-read that finds the damage.
struct CorruptingVerifier;

impl WriteVerifier for CorruptingVerifier {
    fn verify(
        &self,
        path: &Path,
        title: Option<&str>,
        artist: Option<&str>,
    ) -> Result<(), AppError> {
        fs::write(path, b"garbage").unwrap();
        ReadBackVerifier.verify(path, title, artist)
    }
}

#[test]
fn writing_an_mp3_changes_title_and_artist_only() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    add_album(&path, "Old Album");
    let before = tags_of(&path);
    let audio_before = mp3_audio(&path);

    sandbox
        .writer()
        .write_title_artist(&path, Some("New Song"), Some("New Singer"))
        .unwrap();

    let after = tags_of(&path);
    assert_eq!(after.title.as_deref(), Some("New Song"));
    assert_eq!(after.artist.as_deref(), Some("New Singer"));
    assert_eq!(after.album, before.album);
    assert_eq!(after.album.as_deref(), Some("Old Album"));
    assert_eq!(mp3_audio(&path), audio_before);
    assert_eq!(path.file_name().unwrap(), "tagged.mp3");
    assert_eq!(sandbox.backup_count(), 0);
}

#[test]
fn writing_an_m4a_works_the_same() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tone.m4a");
    let duration = DurationProbe::probe(&path);

    sandbox
        .writer()
        .write_title_artist(&path, Some("M4A Song"), Some("M4A Singer"))
        .unwrap();

    let after = tags_of(&path);
    assert_eq!(after.title.as_deref(), Some("M4A Song"));
    assert_eq!(after.artist.as_deref(), Some("M4A Singer"));
    assert_eq!(DurationProbe::probe(&path), duration);
    assert_eq!(sandbox.backup_count(), 0);
}

#[test]
fn an_untagged_mp3_gets_an_id3v2_tag() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tone-cbr.mp3");
    let audio_before = mp3_audio(&path);
    fs::write(&path, &audio_before).unwrap();
    assert!(lofty::read_from_path(&path)
        .unwrap()
        .primary_tag()
        .is_none());

    sandbox
        .writer()
        .write_title_artist(&path, Some("Song"), Some("Singer"))
        .unwrap();

    let after = tags_of(&path);
    assert_eq!(after.title.as_deref(), Some("Song"));
    assert_eq!(after.artist.as_deref(), Some("Singer"));
    assert_eq!(mp3_audio(&path), audio_before);
}

#[test]
fn a_read_only_file_fails_with_the_read_only_message_and_stays_unchanged() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    let original = fs::read(&path).unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();

    let result = sandbox
        .writer()
        .write_title_artist(&path, Some("New"), Some("New"));

    match result {
        Err(error @ AppError::TagWrite(_)) => assert_eq!(error.to_string(), READ_ONLY_MESSAGE),
        other => panic!("expected TagWrite, got {other:?}"),
    }
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(sandbox.backup_count(), 0);
}

#[test]
fn a_failed_verification_restores_the_original_bytes() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    let original = fs::read(&path).unwrap();
    let writer = TagWriter::with_verifier(sandbox.backups(), Arc::new(CorruptingVerifier));

    let result = writer.write_title_artist(&path, Some("New"), Some("New"));

    assert!(matches!(result, Err(AppError::TagWrite(_))));
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(sandbox.backup_count(), 0);
}
