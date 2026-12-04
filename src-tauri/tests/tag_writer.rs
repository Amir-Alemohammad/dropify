mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::copy_fixture;
use dropify_lib::errors::AppError;
use dropify_lib::metadata::{DurationProbe, ReadBackVerifier, TagWriter, WriteVerifier};
use lofty::file::TaggedFileExt;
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

    fn fixture_path(name: &str) -> PathBuf {
        common::fixture(name)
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

const ID3V1_TAIL: [u8; 128] = {
    let mut tail = [0u8; 128];
    tail[0] = b'T';
    tail[1] = b'A';
    tail[2] = b'G';
    tail[3] = b'O';
    tail
};

fn frame_v23(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut frame = id.to_vec();
    frame.extend((body.len() as u32).to_be_bytes());
    frame.extend([0, 0]);
    frame.extend(body);
    frame
}

/// An ID3v2.3 file built by hand (no lofty round trip): TIT2, TPE1, TALB, a TXXX frame, the
/// audio of `tone-cbr.mp3`, and an ID3v1 tag at the end.
fn v23_mp3_with_extras(path: &Path) {
    let audio = mp3_audio(&Sandbox::fixture_path("tone-cbr.mp3"));
    let frames: Vec<u8> = [
        frame_v23(b"TIT2", b"\0Old Song"),
        frame_v23(b"TPE1", b"\0Old Singer"),
        frame_v23(b"TALB", b"\0Old Album"),
        frame_v23(b"TXXX", b"\0note\0keep-me"),
    ]
    .concat();
    let mut bytes = b"ID3\x03\x00\x00".to_vec();
    let len = frames.len();
    bytes.extend([
        (len >> 21) as u8 & 0x7f,
        (len >> 14) as u8 & 0x7f,
        (len >> 7) as u8 & 0x7f,
        len as u8 & 0x7f,
    ]);
    bytes.extend(frames);
    bytes.extend(audio);
    bytes.extend(ID3V1_TAIL);
    fs::write(path, bytes).unwrap();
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
fn writing_an_mp3_keeps_the_version_the_other_frames_and_the_audio() {
    let sandbox = Sandbox::new();
    let path = sandbox.dir.path().join("v23.mp3");
    v23_mp3_with_extras(&path);
    let audio_before = mp3_audio(&path);

    sandbox
        .writer()
        .write_title_artist(&path, Some("New Song"), Some("New Singer"))
        .unwrap();

    let after = tags_of(&path);
    assert_eq!(after.title.as_deref(), Some("New Song"));
    assert_eq!(after.artist.as_deref(), Some("New Singer"));
    assert_eq!(after.album.as_deref(), Some("Old Album"));
    let bytes = fs::read(&path).unwrap();
    assert_eq!(bytes[3], 3, "ID3v2.3 must stay ID3v2.3");
    assert!(bytes.windows(7).any(|w| w == b"keep-me"));
    assert_eq!(mp3_audio(&path), audio_before, "audio and the ID3v1 tag");
    assert!(bytes.ends_with(&ID3V1_TAIL));
    assert_eq!(path.file_name().unwrap(), "v23.mp3");
    assert_eq!(sandbox.backup_count(), 0);
}

#[test]
fn a_new_tag_on_an_untagged_mp3_is_id3v24() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tone-cbr.mp3");
    let audio = mp3_audio(&path);
    fs::write(&path, &audio).unwrap();

    sandbox
        .writer()
        .write_title_artist(&path, Some("Song"), None)
        .unwrap();

    assert_eq!(fs::read(&path).unwrap()[3], 4);
    assert_eq!(tags_of(&path).title.as_deref(), Some("Song"));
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

fn writing_with(sandbox: &Sandbox, verifier: impl WriteVerifier + 'static) -> TagWriter {
    TagWriter::with_verifier(sandbox.backups(), Arc::new(verifier))
}

fn set_readonly(path: &Path, readonly: bool) {
    let mut permissions = fs::metadata(path).unwrap().permissions();
    permissions.set_readonly(readonly);
    fs::set_permissions(path, permissions).unwrap();
}

#[test]
fn a_file_the_owner_cannot_write_is_read_only_even_with_other_write_bits() {
    use std::os::unix::fs::PermissionsExt;
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o464)).unwrap();
    let original = fs::read(&path).unwrap();

    let result = sandbox.writer().write_title_artist(&path, Some("N"), None);

    match result {
        Err(error @ AppError::TagWrite(_)) => assert_eq!(error.to_string(), READ_ONLY_MESSAGE),
        other => panic!("expected TagWrite, got {other:?}"),
    }
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(sandbox.backup_count(), 0);
}

#[test]
fn a_file_that_cannot_be_parsed_is_left_alone_without_a_false_restore_error() {
    let sandbox = Sandbox::new();
    let path = sandbox.dir.path().join("broken.mp3");
    fs::write(&path, vec![0x42u8; 4096]).unwrap();
    let past = std::time::SystemTime::now() - std::time::Duration::from_secs(86_400);
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(past)
        .unwrap();

    let result = sandbox.writer().write_title_artist(&path, Some("N"), None);

    let message = result.unwrap_err().to_string();
    assert!(!message.contains("restored"), "{message}");
    assert_eq!(fs::read(&path).unwrap(), vec![0x42u8; 4096]);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), past);
    assert_eq!(sandbox.backup_count(), 0);
}

/// Damages the file, then locks it so the restore cannot write.
struct LockingVerifier;

impl WriteVerifier for LockingVerifier {
    fn verify(&self, path: &Path, _: Option<&str>, _: Option<&str>) -> Result<(), AppError> {
        fs::write(path, b"garbage").unwrap();
        set_readonly(path, true);
        Err(AppError::Decode("boom".to_owned()))
    }
}

#[test]
fn a_failed_restore_keeps_the_backup_and_the_original_error() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    let original = fs::read(&path).unwrap();

    let result = writing_with(&sandbox, LockingVerifier).write_title_artist(&path, Some("N"), None);

    let message = result.unwrap_err().to_string();
    assert!(message.contains("boom") && message.contains("could not be restored"));
    assert_eq!(sandbox.backup_count(), 1);
    let backup = fs::read_dir(sandbox.backups())
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    assert_eq!(fs::read(backup.path()).unwrap(), original);
}

#[test]
fn a_failed_verification_restores_the_modification_time_and_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let past = std::time::SystemTime::now() - std::time::Duration::from_secs(86_400);
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(past)
        .unwrap();

    let result =
        writing_with(&sandbox, CorruptingVerifier).write_title_artist(&path, Some("N"), None);

    assert!(result.is_err());
    let metadata = fs::metadata(&path).unwrap();
    assert_eq!(metadata.modified().unwrap(), past);
    assert_eq!(metadata.permissions().mode() & 0o777, 0o640);
}

struct PanickingVerifier;

impl WriteVerifier for PanickingVerifier {
    fn verify(&self, path: &Path, _: Option<&str>, _: Option<&str>) -> Result<(), AppError> {
        fs::write(path, b"garbage").unwrap();
        panic!("verifier panic");
    }
}

#[test]
fn a_panic_after_the_write_still_restores_the_original_bytes() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    let original = fs::read(&path).unwrap();
    let writer = writing_with(&sandbox, PanickingVerifier);

    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = writer.write_title_artist(&path, Some("N"), None);
    }));

    assert!(outcome.is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(sandbox.backup_count(), 0);
}

#[test]
fn a_backup_that_cannot_be_made_stops_before_any_write() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    let original = fs::read(&path).unwrap();
    let blocker = sandbox.dir.path().join("not-a-folder");
    fs::write(&blocker, b"x").unwrap();

    let writer = TagWriter::new(blocker.join("backups"));
    let result = writer.write_title_artist(&path, Some("N"), None);

    assert!(matches!(result, Err(AppError::TagWrite(_))));
    assert_eq!(fs::read(&path).unwrap(), original);
}

#[test]
fn an_m4a_keeps_its_other_fields() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("cover.m4a");
    let others = |path: &Path| -> Vec<String> {
        let tagged = lofty::read_from_path(path).unwrap();
        let tag = tagged.primary_tag().unwrap();
        let mut keys: Vec<String> = tag
            .items()
            .map(|item| format!("{:?}", item.key()))
            .filter(|key| !key.contains("TrackTitle") && !key.contains("TrackArtist"))
            .collect();
        keys.sort();
        keys
    };
    let before = others(&path);
    let pictures = lofty::read_from_path(&path)
        .unwrap()
        .primary_tag()
        .unwrap()
        .picture_count();

    sandbox
        .writer()
        .write_title_artist(&path, Some("T"), Some("A"))
        .unwrap();

    assert_eq!(others(&path), before);
    let after = lofty::read_from_path(&path).unwrap();
    assert_eq!(after.primary_tag().unwrap().picture_count(), pictures);
    assert_eq!(tags_of(&path).title.as_deref(), Some("T"));
}
