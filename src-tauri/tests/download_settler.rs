mod common;

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

use common::fixture;
use common::handmade_id3_tag::HandmadeId3Tag;
use dropify_lib::constants::limits::MIN_AUDIO_BYTES;
use dropify_lib::constants::timing::{
    SETTLE_GIVE_UP_AFTER, SETTLE_POLLED_UNDECODABLE_AFTER, SETTLE_STABLE_FOR,
};
use dropify_lib::library::TickClock;
use dropify_lib::types::{FileActivity, SettleOutcome};
use dropify_lib::watcher::{DecodeProbe, DownloadSettler, PlayableProbe};
use tempfile::TempDir;

const STABLE_MS: u64 = SETTLE_STABLE_FOR.as_millis() as u64;
const GIVE_UP_MS: u64 = SETTLE_GIVE_UP_AFTER.as_millis() as u64;
const POLLED_UNDECODABLE_MS: u64 = SETTLE_POLLED_UNDECODABLE_AFTER.as_millis() as u64;
const BIG: usize = MIN_AUDIO_BYTES as usize + 1024;

#[derive(Default)]
struct FakeTicks(AtomicU64);

impl FakeTicks {
    fn advance(&self, ms: u64) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }
}

impl TickClock for FakeTicks {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

struct FakeProbe {
    playable: AtomicBool,
    calls: AtomicUsize,
}

impl DecodeProbe for FakeProbe {
    fn is_playable(&self, _path: &Path) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.playable.load(Ordering::SeqCst)
    }
}

struct Harness {
    dir: TempDir,
    clock: Arc<FakeTicks>,
    playable: Arc<FakeProbe>,
    settler: DownloadSettler,
}

impl Harness {
    fn new() -> Self {
        let clock = Arc::new(FakeTicks::default());
        let playable = Arc::new(FakeProbe {
            playable: AtomicBool::new(true),
            calls: AtomicUsize::new(0),
        });
        let settler = DownloadSettler::new(clock.clone(), playable.clone());
        Self {
            dir: TempDir::new().unwrap(),
            clock,
            playable,
            settler,
        }
    }

    fn file(&self, name: &str, bytes: usize) -> PathBuf {
        let path = self.dir.path().join(name);
        fs::write(&path, vec![0u8; bytes]).unwrap();
        path
    }

    fn append(&self, path: &Path, bytes: usize) {
        let mut file = OpenOptions::new().append(true).open(path).unwrap();
        file.write_all(&vec![0u8; bytes]).unwrap();
    }

    fn wait(&mut self, ms: u64) -> Vec<SettleOutcome> {
        self.clock.advance(ms);
        self.settler.poll()
    }
}

#[test]
fn growing_file_stays_pending_until_size_is_stable() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.settler.observe(&path, FileActivity::Written);
    assert!(h.wait(0).is_empty());
    for _ in 0..4 {
        h.append(&path, 10);
        h.settler.observe(&path, FileActivity::Written);
        assert!(h.wait(STABLE_MS - 1).is_empty());
    }
    h.settler.observe(&path, FileActivity::Closed);
    assert!(h.wait(STABLE_MS - 1).is_empty());
    assert_eq!(h.wait(1), vec![SettleOutcome::Settled(path)]);
}

#[test]
fn stable_but_never_closed_stays_pending() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.settler.observe(&path, FileActivity::Written);
    h.wait(0);
    assert!(h.wait(STABLE_MS * 10).is_empty());
    h.settler.observe(&path, FileActivity::Closed);
    assert_eq!(h.wait(0), vec![SettleOutcome::Settled(path)]);
}

#[test]
fn settles_exactly_once() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.settler.observe(&path, FileActivity::Written);
    h.settler.observe(&path, FileActivity::Closed);
    h.wait(0);
    assert_eq!(h.wait(STABLE_MS), vec![SettleOutcome::Settled(path)]);
    assert!(h.wait(STABLE_MS).is_empty());
}

#[test]
fn reopen_after_close_waits_for_the_next_close() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.settler.observe(&path, FileActivity::Written);
    h.settler.observe(&path, FileActivity::Closed);
    h.wait(0);
    h.settler.observe(&path, FileActivity::Written);
    assert!(h.wait(STABLE_MS * 2).is_empty());
    h.settler.observe(&path, FileActivity::Closed);
    assert_eq!(h.wait(0), vec![SettleOutcome::Settled(path)]);
}

/// R104: a complete download that does not decode is listed (playback reports the error),
/// instead of being held for good.
#[test]
fn undecodable_file_settles_once_stable_and_closed() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.playable.playable.store(false, Ordering::SeqCst);
    h.settler.observe(&path, FileActivity::Written);
    h.settler.observe(&path, FileActivity::Closed);
    h.wait(0);
    assert!(h.wait(STABLE_MS - 1).is_empty());
    assert_eq!(h.wait(1), vec![SettleOutcome::Settled(path.clone())]);
    assert!(!h.settler.pending().contains(&path));
}

#[test]
fn undecodable_file_still_open_never_settles() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.playable.playable.store(false, Ordering::SeqCst);
    h.settler.observe(&path, FileActivity::Written);
    h.wait(0);
    assert!(h.wait(GIVE_UP_MS - 1).is_empty());
    assert_eq!(h.wait(1), vec![SettleOutcome::GaveUp(path.clone())]);
    assert!(h.settler.pending().contains(&path));
    assert_eq!(h.playable.calls.load(Ordering::SeqCst), 0);
}

/// The fake clock is cumulative: the waits add up to exactly the 60 s window.
#[test]
fn polled_undecodable_file_settles_after_a_minute_of_stability() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.playable.playable.store(false, Ordering::SeqCst);
    h.settler.observe_polled(&path);
    h.wait(0);
    assert!(h.wait(STABLE_MS).is_empty());
    assert!(h.wait(POLLED_UNDECODABLE_MS - STABLE_MS - 1).is_empty());
    assert_eq!(
        h.playable.calls.load(Ordering::SeqCst),
        1,
        "probed once until the file changes"
    );
    assert_eq!(h.wait(1), vec![SettleOutcome::Settled(path)]);
}

#[test]
fn polled_file_that_starts_decoding_after_it_changes_settles_at_once() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.playable.playable.store(false, Ordering::SeqCst);
    h.settler.observe_polled(&path);
    h.wait(0);
    assert!(h.wait(STABLE_MS).is_empty());
    h.playable.playable.store(true, Ordering::SeqCst);
    h.append(&path, 10);
    h.wait(0);
    assert!(h.wait(STABLE_MS - 1).is_empty());
    assert_eq!(h.wait(1), vec![SettleOutcome::Settled(path)]);
    assert_eq!(h.playable.calls.load(Ordering::SeqCst), 2);
}

#[test]
fn telegram_reopen_sequence_waits_three_seconds_after_the_last_write() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.settler.observe(&path, FileActivity::Written);
    h.settler.observe(&path, FileActivity::Closed);
    h.clock.advance(STABLE_MS);
    assert_eq!(h.wait(0), vec![SettleOutcome::Settled(path.clone())]);
    h.settler.observe(&path, FileActivity::Written);
    h.settler.observe(&path, FileActivity::Written);
    h.settler.observe(&path, FileActivity::Closed);
    assert!(h.wait(STABLE_MS - 1).is_empty());
    assert_eq!(h.wait(1), vec![SettleOutcome::Settled(path)]);
}

#[test]
fn gives_up_on_a_download_left_idle_and_open() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.settler.observe(&path, FileActivity::Written);
    h.wait(0);
    assert!(h.wait(GIVE_UP_MS - 1).is_empty());
    assert_eq!(h.wait(1), vec![SettleOutcome::GaveUp(path.clone())]);
    assert!(
        h.settler.pending().contains(&path),
        "a given-up path stays held (R98)"
    );
}

#[test]
fn a_given_up_path_is_released_by_its_removal_and_held_again_by_new_activity() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.settler.observe(&path, FileActivity::Written);
    h.wait(GIVE_UP_MS);
    assert!(h.settler.pending().contains(&path));
    assert!(h.wait(STABLE_MS).is_empty(), "no longer probed or reported");
    h.settler.observe(&path, FileActivity::Closed);
    assert_eq!(
        h.wait(STABLE_MS),
        vec![SettleOutcome::Settled(path.clone())]
    );
    assert!(!h.settler.pending().contains(&path));

    h.settler.observe(&path, FileActivity::Written);
    h.wait(GIVE_UP_MS);
    h.settler.forget(&path);
    assert!(!h.settler.pending().contains(&path));
}

#[test]
fn growing_download_is_held_past_the_give_up_time() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.settler.observe(&path, FileActivity::Written);
    for _ in 0..(GIVE_UP_MS / 200_000 + 2) {
        h.append(&path, 10);
        h.settler.observe(&path, FileActivity::Written);
        assert!(h.wait(200_000).is_empty());
    }
    assert!(h.settler.pending().contains(&path));
    assert_eq!(h.wait(GIVE_UP_MS), vec![SettleOutcome::GaveUp(path)]);
}

#[test]
fn hidden_and_unsupported_names_are_ignored() {
    let mut h = Harness::new();
    for name in [".hidden.mp3", "notes.txt", "noext"] {
        let path = h.file(name, BIG);
        assert_eq!(
            h.settler.observe(&path, FileActivity::Written),
            SettleOutcome::Ignored
        );
        assert_eq!(h.settler.observe_polled(&path), SettleOutcome::Ignored);
        assert!(!h.settler.pending().contains(&path));
    }
    assert!(h.wait(STABLE_MS * 2).is_empty());
}

#[test]
fn small_file_is_ignored_once_stable() {
    let mut h = Harness::new();
    let path = h.file("tiny.mp3", 100);
    h.settler.observe(&path, FileActivity::Written);
    h.settler.observe(&path, FileActivity::Closed);
    h.wait(0);
    assert_eq!(h.wait(STABLE_MS), vec![SettleOutcome::Ignored]);
    assert!(!h.settler.pending().contains(&path));
}

#[test]
fn vanished_file_is_forgotten_silently() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.settler.observe(&path, FileActivity::Written);
    fs::remove_file(&path).unwrap();
    assert!(h.wait(STABLE_MS).is_empty());
    assert!(!h.settler.pending().contains(&path));
}

#[test]
fn polled_candidate_settles_without_a_close() {
    let mut h = Harness::new();
    let path = h.file("a.mp3", BIG);
    h.settler.observe_polled(&path);
    h.wait(0);
    assert!(h.wait(STABLE_MS - 1).is_empty());
    assert_eq!(h.wait(1), vec![SettleOutcome::Settled(path)]);
}

#[test]
fn pending_set_tracks_candidates_until_they_end() {
    let mut h = Harness::new();
    let settled = h.file("a.mp3", BIG);
    let dropped = h.file("b.mp3", BIG);
    let pending = h.settler.pending();
    h.settler.observe_polled(&settled);
    h.settler.observe(&dropped, FileActivity::Written);
    assert!(pending.contains(&settled) && pending.contains(&dropped));
    assert_eq!(pending.snapshot().len(), 2);
    h.settler.forget(&dropped);
    assert!(!pending.contains(&dropped));
    h.wait(0);
    h.wait(STABLE_MS);
    assert!(!pending.contains(&settled));
}

#[test]
fn real_probe_accepts_vorbis_and_rejects_opus() {
    let dir = TempDir::new().unwrap();
    let vorbis = dir.path().join("tone.ogg");
    let opus = dir.path().join("tone-opus.ogg");
    fs::copy(fixture("tone.ogg"), &vorbis).unwrap();
    fs::copy(fixture("tone-opus.ogg"), &opus).unwrap();
    assert!(PlayableProbe.is_playable(&vorbis));
    assert!(!PlayableProbe.is_playable(&opus));
}

/// R104: audio behind a large ID3v2 tag holding false frame headers is playable.
#[test]
fn real_probe_accepts_an_mp3_behind_a_large_id3v2_tag() {
    let dir = TempDir::new().unwrap();
    let tags = [HandmadeId3Tag::v2_3(150 * 1024)];
    let path = HandmadeId3Tag::write_mp3(dir.path(), "a.mp3", &tags, &fixture("tone-cbr.mp3"));
    assert!(PlayableProbe.is_playable(&path));
}
