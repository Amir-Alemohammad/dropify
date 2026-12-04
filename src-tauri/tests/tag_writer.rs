mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::copy_fixture;
use dropify_lib::errors::AppError;
use dropify_lib::metadata::{
    DurationProbe, ReadBackVerifier, TagBackupOrphans, TagWriter, WriteVerifier,
};
use lofty::config::{ParseOptions, WriteOptions};
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::mp4::Mp4File;
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::Accessor;
use lofty::tag::{Tag, TagType};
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

    /// Backup copies, without their `.path` sidecars.
    fn backup_copies(&self) -> Vec<PathBuf> {
        backup_copies_in(&self.backups())
    }

    fn backup_count(&self) -> usize {
        self.backup_copies().len()
    }

    /// Every file in the backup folder, sidecars included.
    fn backup_files(&self) -> usize {
        fs::read_dir(self.backups()).map_or(0, Iterator::count)
    }
}

fn backup_copies_in(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir).map_or(Vec::new(), |entries| {
        entries
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_none_or(|ext| ext != "path"))
            .collect()
    })
}

/// Reads by content: an Opus stream sits in an `.ogg` file, which lofty takes for Vorbis.
fn read_tagged(path: &Path) -> lofty::file::TaggedFile {
    lofty::probe::Probe::open(path)
        .unwrap()
        .guess_file_type()
        .unwrap()
        .read()
        .unwrap()
}

struct Tags {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
}

fn tags_of(path: &Path) -> Tags {
    let tagged = read_tagged(path);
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

/// Its ID3v1 tail has an empty year, which lofty's strict read refuses; the writer hides the
/// ID3v1 tag from that read because it never rewrites it.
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
    let past = a_day_ago();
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
    assert_close(fs::metadata(&path).unwrap().modified().unwrap(), past);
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
    assert_eq!(
        message.matches("Couldn't save into the file").count(),
        1,
        "{message}"
    );
    assert_eq!(sandbox.backup_count(), 1);
    let backup = sandbox.backup_copies().remove(0);
    assert_eq!(fs::read(backup).unwrap(), original);
}

#[test]
fn a_backup_left_by_a_failed_restore_names_its_original_and_is_reported_not_restored() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");

    let _ = writing_with(&sandbox, LockingVerifier).write_title_artist(&path, Some("N"), None);

    let orphans = TagBackupOrphans::new(sandbox.backups()).find();
    assert_eq!(orphans.len(), 1);
    assert_eq!(orphans[0].original.as_deref(), Some(path.as_path()));
    assert_eq!(orphans[0].copy, sandbox.backup_copies()[0]);
    TagBackupOrphans::new(sandbox.backups()).log();
    assert_eq!(fs::read(&path).unwrap(), b"garbage");
    assert_eq!(sandbox.backup_files(), 2);
}

#[test]
fn an_empty_or_absent_backup_folder_has_no_orphans() {
    let sandbox = Sandbox::new();

    assert!(TagBackupOrphans::new(sandbox.backups()).find().is_empty());
}

#[test]
fn a_successful_write_leaves_neither_copy_nor_sidecar() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");

    sandbox
        .writer()
        .write_title_artist(&path, Some("N"), None)
        .unwrap();

    assert_eq!(sandbox.backup_files(), 0);
}

/// The first bytes of an AIFF file: lofty identifies it by content and has no tag-write path
/// for it here, whatever the extension says.
fn aiff_header() -> Vec<u8> {
    let mut bytes = b"FORM".to_vec();
    bytes.extend(4096u32.to_be_bytes());
    bytes.extend(b"AIFF");
    bytes.resize(4096, 0);
    bytes
}

#[test]
fn a_file_of_another_kind_is_refused_with_one_plain_message() {
    let sandbox = Sandbox::new();
    let path = sandbox.dir.path().join("really-aiff.mp3");
    fs::write(&path, aiff_header()).unwrap();

    let result = sandbox.writer().write_title_artist(&path, Some("N"), None);

    assert_eq!(
        result.unwrap_err().to_string(),
        "Couldn't save into the file: tags cannot be written into this kind of file. \
         Your change is saved in Dropify."
    );
    assert_eq!(fs::read(&path).unwrap(), aiff_header());
    assert_eq!(sandbox.backup_files(), 0);
}

/// Runs the real check, but expecting a title the writer did not write.
struct WrongTitleVerifier;

impl WriteVerifier for WrongTitleVerifier {
    fn verify(&self, path: &Path, _: Option<&str>, artist: Option<&str>) -> Result<(), AppError> {
        ReadBackVerifier.verify(path, Some("Something else"), artist)
    }
}

#[test]
fn a_field_that_reads_back_differently_says_so_and_restores_the_file() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    let original = fs::read(&path).unwrap();

    let result =
        writing_with(&sandbox, WrongTitleVerifier).write_title_artist(&path, Some("N"), None);

    assert_eq!(
        result.unwrap_err().to_string(),
        "Couldn't save into the file: the title did not read back as written. \
         Your change is saved in Dropify."
    );
    assert_eq!(fs::read(&path).unwrap(), original);
}

/// A v2.3 MP3 with the given frames between TIT2 and TALB.
fn v23_mp3_with(path: &Path, middle: Vec<u8>) {
    let audio = mp3_audio(&Sandbox::fixture_path("tone-cbr.mp3"));
    let frames: Vec<u8> = [
        frame_v23(b"TIT2", b"\0Old Song"),
        middle,
        frame_v23(b"TALB", b"\0Old Album"),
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
    fs::write(path, bytes).unwrap();
}

const UNREADABLE_TAGS_MESSAGE: &str = "Couldn't save into the file: its tags could not be read \
     completely. Your change is saved in Dropify.";

/// A frame whose ID has a character ID3v2 does not allow: a lenient read skips it, so a
/// rewrite of the tag would drop it.
#[test]
fn a_frame_a_lenient_read_would_drop_makes_the_write_refused_and_the_file_untouched() {
    let sandbox = Sandbox::new();
    let path = sandbox.dir.path().join("bad-frame.mp3");
    v23_mp3_with(&path, frame_v23(b"TX+X", b"\0keep-me-too"));
    let original = fs::read(&path).unwrap();

    let result = sandbox
        .writer()
        .write_title_artist(&path, Some("New"), Some("New"));

    assert_eq!(result.unwrap_err().to_string(), UNREADABLE_TAGS_MESSAGE);
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(sandbox.backup_files(), 0);
}

/// UTF-16 text with an unpaired surrogate cannot be decoded at all.
#[test]
fn a_frame_with_undecodable_text_makes_the_write_refused_and_the_file_untouched() {
    let sandbox = Sandbox::new();
    let path = sandbox.dir.path().join("bad-text.mp3");
    v23_mp3_with(
        &path,
        frame_v23(b"TPE2", b"\x01\xFF\xFE\x00\xD8A\x00\x00\x00"),
    );
    let original = fs::read(&path).unwrap();

    let result = sandbox
        .writer()
        .write_title_artist(&path, Some("New"), Some("New"));

    assert_eq!(result.unwrap_err().to_string(), UNREADABLE_TAGS_MESSAGE);
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(sandbox.backup_files(), 0);
}

#[test]
fn a_failed_verification_restores_the_modification_time_and_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let past = a_day_ago();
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
    assert_close(metadata.modified().unwrap(), past);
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

/// A day ago in whole seconds, so any file system's timestamp granularity keeps it.
fn a_day_ago() -> std::time::SystemTime {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds - 86_400)
}

fn assert_close(found: std::time::SystemTime, expected: std::time::SystemTime) {
    let gap = found
        .duration_since(expected)
        .unwrap_or_else(|e| e.duration());
    assert!(gap < std::time::Duration::from_secs(2), "{gap:?} apart");
}

/// Adds album, genre, comment and a cover so a write has other fields to keep. The lofty
/// round trip only builds the fixture; the comparison is between this file and the written one.
fn add_other_fields(path: &Path) {
    let mut tagged = read_tagged(path);
    if tagged.primary_tag().is_none() {
        tagged.insert_tag(Tag::new(tagged.primary_tag_type()));
    }
    let tag = tagged.primary_tag_mut().unwrap();
    tag.set_album("Other Album".to_owned());
    tag.set_genre("Other Genre".to_owned());
    tag.set_comment("Other comment".to_owned());
    let cover = common::embedded_picture::png_bytes(8, 8, image::Rgba([1, 2, 3, 255]));
    tag.push_picture(
        Picture::unchecked(cover)
            .pic_type(PictureType::CoverFront)
            .mime_type(MimeType::Png)
            .build(),
    );
    tagged.save_to_path(path, WriteOptions::default()).unwrap();
}

/// Every item except title and artist as (key, value), and the picture count.
fn other_fields(path: &Path) -> (Vec<(String, String)>, u32) {
    let tagged = read_tagged(path);
    let tag = tagged.primary_tag().unwrap();
    let mut items: Vec<(String, String)> = tag
        .items()
        .map(|item| (format!("{:?}", item.key()), format!("{:?}", item.value())))
        .filter(|(key, _)| !key.contains("TrackTitle") && !key.contains("TrackArtist"))
        .collect();
    items.sort();
    (items, tag.picture_count())
}

fn assert_writes_and_keeps_other_fields(fixture: &str) {
    let sandbox = Sandbox::new();
    let path = sandbox.music(fixture);
    add_other_fields(&path);
    let before = other_fields(&path);
    assert!(before.0.len() >= 3 && before.1 >= 1, "{before:?}");
    let duration = DurationProbe::probe(&path);

    sandbox
        .writer()
        .write_title_artist(&path, Some("New Title"), Some("New Artist"))
        .unwrap();

    let after = tags_of(&path);
    assert_eq!(after.title.as_deref(), Some("New Title"));
    assert_eq!(after.artist.as_deref(), Some("New Artist"));
    assert_eq!(other_fields(&path), before);
    assert_eq!(DurationProbe::probe(&path), duration);
    assert_eq!(sandbox.backup_count(), 0);
}

#[test]
fn a_wav_keeps_its_other_fields() {
    assert_writes_and_keeps_other_fields("tone.wav");
}

#[test]
fn a_flac_keeps_its_other_fields() {
    assert_writes_and_keeps_other_fields("tone.flac");
}

#[test]
fn an_ogg_vorbis_keeps_its_other_fields() {
    assert_writes_and_keeps_other_fields("tone.ogg");
}

#[test]
fn an_opus_keeps_its_other_fields() {
    assert_writes_and_keeps_other_fields("tone-opus.ogg");
}

#[test]
fn an_m4a_keeps_its_other_fields() {
    assert_writes_and_keeps_other_fields("cover.m4a");
}

/// The payload of the top-level `mdat` box.
fn mdat_payload(bytes: &[u8]) -> Vec<u8> {
    let mut at = 0;
    while at + 8 <= bytes.len() {
        let size = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        if &bytes[at + 4..at + 8] == b"mdat" {
            return bytes[at + 8..at + size].to_vec();
        }
        at += size;
    }
    panic!("no mdat box");
}

#[test]
fn an_m4a_without_an_ilst_gets_one_and_keeps_its_audio() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tone.m4a");
    TagType::Mp4Ilst
        .remove_from_path(&path, WriteOptions::default())
        .unwrap();
    let mp4 = Mp4File::read_from(&mut fs::File::open(&path).unwrap(), ParseOptions::new()).unwrap();
    assert!(mp4.ilst().is_none(), "the ilst must be gone");
    let duration = DurationProbe::probe(&path);
    let mdat = mdat_payload(&fs::read(&path).unwrap());

    sandbox
        .writer()
        .write_title_artist(&path, Some("M4A New"), Some("M4A Artist"))
        .unwrap();

    let after = tags_of(&path);
    assert_eq!(after.title.as_deref(), Some("M4A New"));
    assert_eq!(after.artist.as_deref(), Some("M4A Artist"));
    assert_eq!(DurationProbe::probe(&path), duration);
    assert_eq!(mdat_payload(&fs::read(&path).unwrap()), mdat);
    assert_eq!(sandbox.backup_count(), 0);
}

#[test]
fn a_codec_without_a_decoder_passes_the_real_verifier_after_a_packet_read() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tone-opus.ogg");

    assert!(ReadBackVerifier.verify(&path, None, None).is_ok());
}

#[test]
fn a_decodable_codec_fails_the_real_verifier_when_its_audio_is_damaged() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tone.flac");
    let mut bytes = fs::read(&path).unwrap();
    bytes.truncate(bytes.len().min(80));
    fs::write(&path, bytes).unwrap();

    assert!(ReadBackVerifier.verify(&path, None, None).is_err());
}

/// Records the mode of the backup file while the write is being verified.
struct BackupModeProbe {
    backups: PathBuf,
    mode: std::sync::Mutex<Option<u32>>,
}

struct SharedProbe(Arc<BackupModeProbe>);

impl WriteVerifier for SharedProbe {
    fn verify(&self, _: &Path, _: Option<&str>, _: Option<&str>) -> Result<(), AppError> {
        use std::os::unix::fs::PermissionsExt;
        let modes: Vec<u32> = fs::read_dir(&self.0.backups)
            .unwrap()
            .map(|entry| {
                fs::metadata(entry.unwrap().path())
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777
            })
            .collect();
        assert_eq!(modes.len(), 2, "a copy and its sidecar");
        assert!(modes.iter().all(|mode| *mode == modes[0]), "{modes:?}");
        *self.0.mode.lock().unwrap() = Some(modes[0]);
        Ok(())
    }
}

#[test]
fn the_backup_file_is_private_to_the_user() {
    let sandbox = Sandbox::new();
    let path = sandbox.music("tagged.mp3");
    let probe = Arc::new(BackupModeProbe {
        backups: sandbox.backups(),
        mode: Default::default(),
    });

    writing_with(&sandbox, SharedProbe(probe.clone()))
        .write_title_artist(&path, Some("N"), None)
        .unwrap();

    assert_eq!(*probe.mode.lock().unwrap(), Some(0o600));
}
