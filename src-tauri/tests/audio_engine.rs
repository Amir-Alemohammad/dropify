mod common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use common::fixture;
use common::null_audio_output::NullAudioOutput;
use common::null_device::NullDevice;
use crossbeam_channel::{Receiver, Sender};
use dropify_lib::constants::timing::{
    OUTPUT_IDLE_RELEASE_TICKS, POSITION_EVENT_INTERVAL, PRELOAD_BEFORE_END,
};
use dropify_lib::player::{AudioEngine, VolumeCurve};
use dropify_lib::types::{EngineCommand, EngineEvent};

/// Safety net only: every wait below is for an event the fake clock has already caused.
const EVENT_TIMEOUT: Duration = Duration::from_secs(10);
/// Upper bound on fake-clock ticks for one track run (about 50 s of fake audio).
const MAX_TICKS: usize = 200;
const MAX_GAP: Duration = Duration::from_millis(50);
const INTERVAL_MS: u64 = POSITION_EVENT_INTERVAL.as_millis() as u64;
const PRELOAD_MS: u64 = PRELOAD_BEFORE_END.as_millis() as u64;
/// Length of `tone.flac`, the first track in the hand-over tests.
const FLAC_MS: u64 = 3_000;
const SHORT_WAV_RATE: u32 = 8_000;
const SHORT_WAV_MS: u32 = 1_000;

/// An engine on its own thread, driven by a fake clock that renders audio into nothing.
struct Harness {
    commands: Sender<EngineCommand>,
    events: Receiver<EngineEvent>,
    device: NullDevice,
}

impl Harness {
    fn new() -> Self {
        let (output, device) = NullAudioOutput::new();
        let (commands, events) = AudioEngine::spawn(Box::new(output));
        Self {
            commands,
            events,
            device,
        }
    }

    fn send(&self, command: EngineCommand) {
        self.commands.send(command).expect("engine is running");
    }

    /// Loads `path` at `start_ms` and takes the engine's acknowledgement.
    fn load(&self, path: PathBuf, start_ms: u64) {
        self.send(EngineCommand::Load { path, start_ms });
        assert!(matches!(self.next_event(), EngineEvent::Loaded));
    }

    fn load_path_and_play(&self, path: PathBuf) {
        self.load(path, 0);
        self.send(EngineCommand::Play);
    }

    fn load_and_play(&self, name: &str) {
        self.load_path_and_play(fixture(name));
    }

    /// Plays `tone.flac` with `tone.wav` asked for next.
    fn play_flac_then_wav(&self) {
        self.load_and_play("tone.flac");
        self.send(EngineCommand::Preload(Some(fixture("tone.wav"))));
    }

    fn next_event(&self) -> EngineEvent {
        self.events
            .recv_timeout(EVENT_TIMEOUT)
            .expect("an engine event")
    }

    fn next_position(&self) -> u64 {
        match self.next_event() {
            EngineEvent::Position(ms) => ms,
            other => panic!("expected a position, got {other:?}"),
        }
    }

    /// One tick of the fake clock, then the position it reports.
    fn tick_position(&self) -> u64 {
        self.device.tick();
        self.next_position()
    }

    /// Ticks until the next track is queued behind the current one.
    fn tick_until_next_is_queued(&self) -> u64 {
        for _ in 0..MAX_TICKS {
            let position = self.tick_position();
            if self.device.queued() == 2 {
                return position;
            }
        }
        panic!("the next track was never queued");
    }

    /// Ticks the fake clock until an event matches `done`; returns every event seen.
    fn run_until(&self, done: impl Fn(&EngineEvent) -> bool) -> Vec<EngineEvent> {
        let mut seen = Vec::new();
        for _ in 0..MAX_TICKS {
            self.device.tick();
            seen.extend(self.events.try_iter());
            if seen.iter().any(&done) {
                return seen;
            }
        }
        panic!("no matching event after {MAX_TICKS} ticks: {seen:?}");
    }

    /// Plays to the end and checks that the track at `next` followed without a gap.
    fn assert_gapless_hand_over_to(&self, next: &Path) {
        let events = self.run_until(is_finished);
        let started = started_paths(&events);
        assert_eq!(started, vec![next.to_path_buf()], "{events:?}");
        let gap = self.device.longest_gap();
        assert!(gap < MAX_GAP, "gap between tracks {gap:?}");
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        let _ = self.commands.send(EngineCommand::Shutdown);
    }
}

fn positions(events: &[EngineEvent]) -> Vec<u64> {
    events
        .iter()
        .filter_map(|event| match event {
            EngineEvent::Position(ms) => Some(*ms),
            _ => None,
        })
        .collect()
}

fn started_paths(events: &[EngineEvent]) -> Vec<PathBuf> {
    events
        .iter()
        .filter_map(|event| match event {
            EngineEvent::NextStarted(path) => Some(path.clone()),
            _ => None,
        })
        .collect()
}

fn is_finished(event: &EngineEvent) -> bool {
    matches!(event, EngineEvent::Finished)
}

/// A mono 16-bit WAV of a 440 Hz tone, `SHORT_WAV_MS` long: a track shorter than the preload
/// time.
fn write_short_wav(dir: &Path) -> PathBuf {
    let frames = SHORT_WAV_RATE * SHORT_WAV_MS / 1_000;
    let data_len = frames * 2;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&SHORT_WAV_RATE.to_le_bytes());
    bytes.extend_from_slice(&(SHORT_WAV_RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for frame in 0..frames {
        let phase = 2.0 * std::f32::consts::PI * 440.0 * frame as f32 / SHORT_WAV_RATE as f32;
        let sample = (phase.sin() * 0.3 * f32::from(i16::MAX)) as i16;
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    let path = dir.join("short.wav");
    std::fs::write(&path, bytes).expect("write short wav");
    path
}

#[test]
fn playing_reports_positions_then_finishes() {
    let engine = Harness::new();
    engine.load_and_play("tone.wav");
    let events = engine.run_until(is_finished);
    let positions = positions(&events);
    assert_eq!(positions.first(), Some(&INTERVAL_MS), "{events:?}");
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "{positions:?}"
    );
    assert!(positions.len() >= 11, "{positions:?}");
    assert!(*positions.last().unwrap() <= 3_000, "{positions:?}");
    assert!(is_finished(events.last().unwrap()), "{events:?}");
}

#[test]
fn pause_stops_ticks_and_time() {
    let engine = Harness::new();
    engine.load_and_play("tone.wav");
    let before = engine.tick_position();
    engine.send(EngineCommand::Pause);
    for _ in 0..4 {
        engine.device.tick();
    }
    engine.send(EngineCommand::Play);
    let after = engine.tick_position();
    assert_eq!(after, before + INTERVAL_MS);
}

#[test]
fn seek_moves_the_next_position_past_the_target() {
    let engine = Harness::new();
    engine.load_and_play("tone-vbr-noxing.mp3");
    engine.tick_position();
    engine.send(EngineCommand::Seek(2_000));
    let landed = engine.next_position();
    assert!(landed >= 2_000, "landed at {landed}");
    let next = engine.tick_position();
    assert!(next >= 2_000 + INTERVAL_MS / 2, "next position {next}");
}

#[test]
fn load_can_start_part_way_in() {
    let engine = Harness::new();
    engine.load(fixture("tone.flac"), 1_000);
    engine.send(EngineCommand::Play);
    let position = engine.tick_position();
    assert!(position >= 1_000 + INTERVAL_MS / 2, "position {position}");
}

#[test]
fn preloaded_next_track_follows_without_a_gap() {
    let engine = Harness::new();
    engine.play_flac_then_wav();
    engine.assert_gapless_hand_over_to(&fixture("tone.wav"));
}

#[test]
fn the_next_track_is_queued_only_in_the_last_two_seconds() {
    let engine = Harness::new();
    engine.play_flac_then_wav();
    let due_at = FLAC_MS - PRELOAD_MS;
    loop {
        let position = engine.tick_position();
        let expected = if position >= due_at { 2 } else { 1 };
        assert_eq!(engine.device.queued(), expected, "at {position} ms");
        if position > due_at {
            break;
        }
    }
}

#[test]
fn seeking_into_the_last_two_seconds_queues_the_next_track_at_once() {
    let engine = Harness::new();
    engine.play_flac_then_wav();
    engine.tick_position();
    assert_eq!(engine.device.queued(), 1);
    engine.send(EngineCommand::Seek(2_500));
    engine.next_position();
    assert_eq!(engine.device.queued(), 2);
    engine.assert_gapless_hand_over_to(&fixture("tone.wav"));
}

#[test]
fn seeking_back_after_the_preload_keeps_the_next_track() {
    let engine = Harness::new();
    engine.play_flac_then_wav();
    engine.tick_until_next_is_queued();
    engine.send(EngineCommand::Seek(500));
    engine.next_position();
    assert_eq!(engine.device.queued(), 1);
    engine.assert_gapless_hand_over_to(&fixture("tone.wav"));
}

#[test]
fn device_loss_in_the_last_two_seconds_keeps_the_next_track() {
    let engine = Harness::new();
    engine.play_flac_then_wav();
    engine.tick_until_next_is_queued();
    engine.device.fail();
    engine.device.tick();
    assert!(matches!(engine.next_event(), EngineEvent::DeviceLost));
    engine.send(EngineCommand::Play);
    engine.assert_gapless_hand_over_to(&fixture("tone.wav"));
}

#[test]
fn a_track_shorter_than_the_preload_time_hands_over_without_a_gap() {
    let dir = tempfile::tempdir().expect("temp dir");
    let short = write_short_wav(dir.path());
    let engine = Harness::new();
    engine.load(short, 0);
    engine.send(EngineCommand::Preload(Some(fixture("tone.flac"))));
    engine.send(EngineCommand::Play);
    engine.assert_gapless_hand_over_to(&fixture("tone.flac"));
}

#[test]
fn a_changed_preload_replaces_the_queued_track() {
    let engine = Harness::new();
    engine.play_flac_then_wav();
    engine.tick_until_next_is_queued();
    engine.send(EngineCommand::Preload(Some(fixture("tone-cbr.mp3"))));
    engine.assert_gapless_hand_over_to(&fixture("tone-cbr.mp3"));
}

#[test]
fn cancelling_a_queued_preload_finishes_instead() {
    let engine = Harness::new();
    engine.play_flac_then_wav();
    engine.tick_until_next_is_queued();
    engine.send(EngineCommand::Preload(None));
    let events = engine.run_until(is_finished);
    assert!(started_paths(&events).is_empty(), "{events:?}");
}

/// Bytes of `tone.flac` left intact when the rest is overwritten with junk: the 8 KiB header
/// and about 1.5 s of audio, so the file still opens and the seek target lies in the junk.
const DAMAGE_AFTER_BYTES: usize = 26 * 1024;
const DAMAGED_SEEK_MS: u64 = 2_000;
/// Audio of the next track already heard when a command arrives between ticks.
const INTO_NEXT: Duration = Duration::from_millis(100);

impl Harness {
    /// Plays `tone.flac` until `tone.wav` is queued, then lets the output move into
    /// `tone.wav` without a tick, so the engine has not seen the hand-over yet.
    fn hand_over_between_ticks(&self) {
        self.play_flac_then_wav();
        self.tick_until_next_is_queued();
        self.device.finish_front_then(INTO_NEXT);
    }

    fn expect_started(&self, next: &Path) {
        match self.next_event() {
            EngineEvent::NextStarted(path) => assert_eq!(path, next),
            other => panic!("expected {next:?} to start, got {other:?}"),
        }
    }

    /// Plays to the end, checking that no other track starts and positions stay in range.
    fn assert_plays_out_alone(&self, from_ms: u64) {
        let events = self.run_until(is_finished);
        assert!(started_paths(&events).is_empty(), "{events:?}");
        let positions = positions(&events);
        assert!(positions.iter().all(|ms| *ms >= from_ms), "{positions:?}");
    }
}

#[test]
fn a_changed_preload_after_an_unseen_hand_over_keeps_the_new_track() {
    let engine = Harness::new();
    engine.hand_over_between_ticks();
    engine.send(EngineCommand::Preload(Some(fixture("tone-cbr.mp3"))));
    engine.expect_started(&fixture("tone.wav"));
    let position = engine.tick_position();
    assert_eq!(position, INTO_NEXT.as_millis() as u64 + INTERVAL_MS);
    engine.assert_gapless_hand_over_to(&fixture("tone-cbr.mp3"));
}

#[test]
fn a_seek_after_an_unseen_hand_over_seeks_the_new_track() {
    let engine = Harness::new();
    engine.hand_over_between_ticks();
    engine.send(EngineCommand::Seek(1_000));
    engine.expect_started(&fixture("tone.wav"));
    assert_eq!(engine.next_position(), 1_000);
    engine.assert_plays_out_alone(1_000);
}

#[test]
fn a_device_loss_after_an_unseen_hand_over_resumes_the_new_track() {
    let engine = Harness::new();
    engine.hand_over_between_ticks();
    engine.device.fail();
    engine.device.tick();
    engine.expect_started(&fixture("tone.wav"));
    assert!(matches!(engine.next_event(), EngineEvent::DeviceLost));
    engine.send(EngineCommand::Play);
    let position = engine.tick_position();
    assert!(
        position > INTO_NEXT.as_millis() as u64,
        "resumed at {position}"
    );
    assert!(position < 1_000, "resumed at {position}");
    engine.assert_plays_out_alone(position);
}

#[test]
fn a_pause_after_an_unseen_hand_over_resumes_the_new_track_after_idle_release() {
    let engine = Harness::new();
    engine.hand_over_between_ticks();
    engine.send(EngineCommand::Pause);
    engine.expect_started(&fixture("tone.wav"));
    for _ in 0..=OUTPUT_IDLE_RELEASE_TICKS {
        engine.device.tick();
    }
    assert!(!engine.device.is_open());
    engine.send(EngineCommand::Play);
    let position = engine.tick_position();
    assert_eq!(position, INTO_NEXT.as_millis() as u64 + INTERVAL_MS);
    engine.assert_plays_out_alone(position);
}

/// Loads a copy of `name` from a temp dir, plays one tick, then lets `spoil` change the file
/// before the engine reopens it to seek to `target_ms`.
fn seek_after_spoiling(name: &str, target_ms: u64, spoil: impl FnOnce(&Path)) -> EngineEvent {
    let dir = tempfile::tempdir().expect("temp dir");
    let copy = dir.path().join(name);
    std::fs::copy(fixture(name), &copy).expect("copy fixture");
    let engine = Harness::new();
    engine.load_path_and_play(copy.clone());
    engine.tick_position();
    spoil(&copy);
    engine.send(EngineCommand::Seek(target_ms));
    engine.next_event()
}

fn error_code(event: EngineEvent) -> &'static str {
    match event {
        EngineEvent::Error(error) => error.code(),
        other => panic!("expected an error, got {other:?}"),
    }
}

#[test]
fn a_seek_in_a_file_deleted_since_loading_is_an_io_error() {
    let event = seek_after_spoiling("tone.flac", 1_000, |path| {
        std::fs::remove_file(path).expect("delete");
    });
    assert_eq!(error_code(event), "io");
}

#[test]
fn a_seek_in_a_file_damaged_since_loading_is_a_decode_error() {
    let event = seek_after_spoiling("tone.flac", 1_000, |path| {
        std::fs::write(path, vec![0x5A; 64 * 1024]).expect("overwrite");
    });
    assert_eq!(error_code(event), "decode_failed");
}

#[test]
fn a_seek_into_audio_unreadable_to_the_end_finishes() {
    let event = seek_after_spoiling("tone.flac", DAMAGED_SEEK_MS, |path| {
        let mut bytes = std::fs::read(path).expect("read");
        let damaged_from = DAMAGE_AFTER_BYTES.min(bytes.len());
        bytes[damaged_from..].fill(0x5A);
        std::fs::write(path, bytes).expect("overwrite");
    });
    assert!(matches!(event, EngineEvent::Finished), "{event:?}");
}

#[test]
fn seeking_past_the_real_end_of_a_file_that_overstates_its_length_finishes() {
    let bytes = std::fs::read(fixture("tone.wav")).expect("read fixture");
    let dir = tempfile::tempdir().expect("temp dir");
    let cut = dir.path().join("cut.wav");
    std::fs::write(&cut, &bytes[..bytes.len() / 2]).expect("write cut wav");
    let engine = Harness::new();
    engine.load_path_and_play(cut);
    engine.tick_position();
    engine.send(EngineCommand::Seek(2_500));
    assert!(matches!(engine.next_event(), EngineEvent::Finished));
}

#[test]
fn a_load_past_the_end_finishes_rather_than_failing() {
    let engine = Harness::new();
    engine.load(fixture("tone.wav"), 60_000);
    assert!(matches!(engine.next_event(), EngineEvent::Finished));
}

#[test]
fn a_load_past_the_real_end_of_a_file_that_overstates_its_length_finishes() {
    let bytes = std::fs::read(fixture("tone.wav")).expect("read fixture");
    let dir = tempfile::tempdir().expect("temp dir");
    let cut = dir.path().join("cut.wav");
    std::fs::write(&cut, &bytes[..bytes.len() / 2]).expect("write cut wav");
    let engine = Harness::new();
    engine.load(cut, 2_500);
    assert!(matches!(engine.next_event(), EngineEvent::Finished));
}

/// Control for the gap measure: a track loaded only after the previous one finished starts
/// at least one tick late.
#[test]
fn a_track_loaded_after_the_end_starts_after_a_gap() {
    let engine = Harness::new();
    engine.load_and_play("tone.flac");
    engine.run_until(is_finished);
    engine.load_and_play("tone.wav");
    engine.run_until(is_finished);
    let gap = engine.device.longest_gap();
    assert!(gap >= MAX_GAP, "gap between tracks {gap:?}");
}

#[test]
fn seeking_past_the_end_finishes_rather_than_failing() {
    let engine = Harness::new();
    engine.load_and_play("tone.wav");
    engine.tick_position();
    engine.send(EngineCommand::Seek(60_000));
    assert!(matches!(engine.next_event(), EngineEvent::Finished));
}

#[test]
fn seeking_past_the_end_starts_the_next_track() {
    let engine = Harness::new();
    engine.play_flac_then_wav();
    engine.tick_position();
    engine.send(EngineCommand::Seek(60_000));
    match engine.next_event() {
        EngineEvent::NextStarted(path) => assert_eq!(path, fixture("tone.wav")),
        other => panic!("expected the next track, got {other:?}"),
    }
    assert!(engine.tick_position() > 0);
}

#[test]
fn volume_follows_the_curve_and_survives_a_new_device() {
    let engine = Harness::new();
    engine.send(EngineCommand::SetVolume(50.0));
    engine.load_and_play("tone.flac");
    engine.tick_position();
    let expected = VolumeCurve::amplitude(50.0);
    assert_eq!(engine.device.amplitude(), expected);
    engine.device.fail();
    engine.device.tick();
    assert!(matches!(engine.next_event(), EngineEvent::DeviceLost));
    engine.send(EngineCommand::Play);
    engine.tick_position();
    assert_eq!(engine.device.amplitude(), expected);
}

#[test]
fn a_truncated_file_reports_a_decode_error() {
    let engine = Harness::new();
    engine.load_and_play("truncated.mp3");
    let events = engine.run_until(|event| matches!(event, EngineEvent::Error(_)));
    assert!(!events.iter().any(is_finished), "{events:?}");
    match events.last() {
        Some(EngineEvent::Error(error)) => assert_eq!(error.code(), "decode_failed"),
        other => panic!("expected an error, got {other:?}"),
    }
}

#[test]
fn a_file_that_cannot_open_reports_an_error_on_load() {
    let engine = Harness::new();
    engine.load(PathBuf::from("/nonexistent/dropify/absent.mp3"), 0);
    match engine.next_event() {
        EngineEvent::Error(error) => assert_eq!(error.code(), "io"),
        other => panic!("expected an error, got {other:?}"),
    }
}

#[test]
fn an_output_that_cannot_open_is_a_device_problem_not_a_track_error() {
    let engine = Harness::new();
    engine.device.refuse_opens(true);
    engine.load_and_play("tone.wav");
    assert!(matches!(engine.next_event(), EngineEvent::DeviceLost));
    engine.device.refuse_opens(false);
    engine.send(EngineCommand::Play);
    assert_eq!(engine.tick_position(), INTERVAL_MS);
}

#[test]
fn device_loss_pauses_and_play_reopens_the_device() {
    let engine = Harness::new();
    engine.load_and_play("tone.flac");
    let before = engine.tick_position();
    engine.device.fail();
    engine.device.tick();
    assert!(matches!(engine.next_event(), EngineEvent::DeviceLost));
    engine.device.tick();
    engine.send(EngineCommand::Play);
    let after = engine.tick_position();
    assert!(after > before, "resumed at {after}, was at {before}");
    assert_eq!(engine.device.opens(), 2);
}

#[test]
fn an_idle_output_is_released_and_reopened_on_play() {
    let engine = Harness::new();
    engine.load_and_play("tone.wav");
    let before = engine.tick_position();
    engine.send(EngineCommand::Pause);
    for _ in 0..OUTPUT_IDLE_RELEASE_TICKS {
        engine.device.tick();
    }
    engine.device.tick();
    assert!(!engine.device.is_open());
    engine.send(EngineCommand::Play);
    assert_eq!(engine.tick_position(), before + INTERVAL_MS);
    assert_eq!(engine.device.opens(), 2);
}

#[test]
fn stop_ends_playback_quietly() {
    let engine = Harness::new();
    engine.load_and_play("tone.wav");
    engine.tick_position();
    engine.send(EngineCommand::Stop);
    engine.send(EngineCommand::Play);
    engine.device.tick();
    engine.load(PathBuf::from("/nonexistent/dropify/marker.mp3"), 0);
    assert!(matches!(engine.next_event(), EngineEvent::Error(_)));
}
