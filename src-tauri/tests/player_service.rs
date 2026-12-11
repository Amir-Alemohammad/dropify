mod common;

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use common::fixture;
use common::null_audio_output::NullAudioOutput;
use common::null_device::NullDevice;
use common::recording_sink::RecordingSink;
use dropify_lib::app::AppState;
use dropify_lib::constants::events::{
    LIBRARY_CHANGED, PLAYER_ERROR, PLAYER_POSITION, PLAYER_QUEUE, PLAYER_STATE,
};
use dropify_lib::constants::timing::{OUTPUT_IDLE_RELEASE_TICKS, POSITION_EVENT_INTERVAL};
use dropify_lib::db::Database;
use dropify_lib::errors::AppError;
use dropify_lib::events::EventEmitter;
use dropify_lib::library::{SystemClock, TrackCatalog, TrackRepository};
use dropify_lib::metadata::CoverCache;
use dropify_lib::paths::AppPaths;
use dropify_lib::player::{PlayerDeps, PlayerService, TrackDecoder, VolumeCurve};
use dropify_lib::settings::SettingsStore;
use dropify_lib::types::{
    AudioFormat, ContextKind, FileEntry, LibraryChanged, PlayContext, PlayerError, PlayerPosition,
    PlayerState, Settings, TrackId, TrackMetadata,
};
use serde_json::Value;
use tempfile::TempDir;

/// Pause between fake-clock ticks, so the player's listener thread can react to engine events.
const TICK_PAUSE: Duration = Duration::from_millis(1);
const INTERVAL_MS: u64 = POSITION_EVENT_INTERVAL.as_millis() as u64;
const NOW: i64 = 1_700_000_000;
/// Safety net only, for waits on the player's own state.
const WAIT: Duration = Duration::from_secs(10);

/// A player on a temp database whose tracks are fixture copies in a temp music folder, playing
/// into a silent output driven by a fake clock.
struct Harness {
    _home: TempDir,
    music: TempDir,
    db: Arc<Database>,
    sink: Arc<RecordingSink>,
    device: NullDevice,
    player: PlayerService,
}

impl Harness {
    fn new() -> Self {
        let home = TempDir::new().unwrap();
        let music = TempDir::new().unwrap();
        let paths = AppPaths::with_root(home.path());
        paths.ensure_dirs().unwrap();
        let settings = Arc::new(SettingsStore::load(&paths));
        let current = settings.get();
        settings
            .update(Settings {
                watched_folder: music.path().to_string_lossy().into_owned(),
                ..current
            })
            .unwrap();
        let db = Arc::new(Database::open_in_memory().unwrap());
        let sink = Arc::new(RecordingSink::default());
        let (output, device) = NullAudioOutput::new();
        let covers = Arc::new(CoverCache::new(&paths.cache_dir().join("covers")));
        let player = PlayerService::start(PlayerDeps::new(
            db.clone(),
            settings,
            EventEmitter::new(sink.clone()),
            Arc::new(TrackCatalog::new(db.clone(), covers, Arc::new(SystemClock))),
            Box::new(output),
        ));
        Self {
            _home: home,
            music,
            db,
            sink,
            device,
            player,
        }
    }

    /// Copies fixture `name` into the music folder as `<title>.<ext>` and stores it as a track.
    fn add(&self, name: &str, title: &str) -> TrackId {
        let duration_ms = TrackDecoder::probe(&fixture(name)).unwrap().duration_ms;
        let rel_path = Self::file_name(name, title);
        std::fs::copy(fixture(name), self.music.path().join(&rel_path)).unwrap();
        self.insert(&rel_path, title, duration_ms)
    }

    /// Stores a track for a file already in the music folder, with the length a scan found.
    fn insert(&self, rel_path: &str, title: &str, duration_ms: u64) -> TrackId {
        let entry = FileEntry {
            rel_path: rel_path.to_owned(),
            abs_path: self.music.path().join(rel_path),
            size: 1,
            modified_at: 0,
            format: Path::new(rel_path)
                .extension()
                .and_then(|extension| AudioFormat::from_extension(&extension.to_string_lossy()))
                .unwrap(),
        };
        let meta = TrackMetadata {
            title: Some(title.to_owned()),
            artist: Some("Artist".to_owned()),
            album: None,
            duration_ms,
            bitrate: None,
            has_cover: false,
            guessed_title: None,
            guessed_artist: None,
        };
        TrackRepository::new(self.db.clone())
            .insert(&entry, rel_path, &meta, NOW)
            .unwrap()
    }

    fn file_name(name: &str, title: &str) -> String {
        let extension = Path::new(name).extension().unwrap().to_string_lossy();
        format!("{title}.{extension}")
    }

    fn path_of(&self, name: &str, title: &str) -> PathBuf {
        self.music.path().join(Self::file_name(name, title))
    }

    fn play(&self, ids: &[TrackId], start: TrackId) -> PlayerState {
        let context = PlayContext {
            kind: ContextKind::All,
            label: "All tracks".to_owned(),
            track_ids: ids.to_vec(),
        };
        self.player.play_context(context, start).unwrap()
    }

    fn states(&self) -> Vec<PlayerState> {
        Self::parse(self.sink.payloads(PLAYER_STATE))
    }

    fn errors(&self) -> Vec<PlayerError> {
        Self::parse(self.sink.payloads(PLAYER_ERROR))
    }

    /// Waits for at least `count` position events and returns their positions.
    fn wait_positions(&self, count: usize) -> Vec<u64> {
        let payloads = self
            .sink
            .wait_until(PLAYER_POSITION, |payloads| payloads.len() >= count);
        Self::parse::<PlayerPosition>(payloads)
            .into_iter()
            .map(|position| position.position_ms)
            .collect()
    }

    /// Waits for a `player:state` event matching `done`.
    fn wait_state(&self, done: impl Fn(&PlayerState) -> bool) -> PlayerState {
        let payloads = self.sink.wait_until(PLAYER_STATE, |payloads| {
            Self::parse::<PlayerState>(payloads.to_vec())
                .iter()
                .any(&done)
        });
        Self::parse::<PlayerState>(payloads)
            .into_iter()
            .rfind(done)
            .unwrap()
    }

    /// Ticks the fake clock until a `player:state` event matches `done`.
    fn tick_until_state(&self, done: impl Fn(&PlayerState) -> bool) -> PlayerState {
        self.tick_until(|| self.states().iter().any(&done));
        self.states().into_iter().rfind(done).unwrap()
    }

    /// Ticks the fake clock until `done` holds, bounded by wall time (not a tick count) so ticks
    /// cannot outrun the listener thread that reacts to engine events.
    fn tick_until(&self, done: impl Fn() -> bool) {
        let deadline = Instant::now() + WAIT;
        while Instant::now() < deadline {
            if done() {
                return;
            }
            self.device.tick();
            thread::sleep(TICK_PAUSE);
        }
        panic!("not done after {WAIT:?}: {:?}", self.states());
    }

    /// Ticks until the output has moved from the current track to the queued one, then once
    /// more, so the engine has also reported the hand-over.
    fn tick_until_handed_over(&self) {
        let queued = Cell::new(false);
        self.tick_until(|| {
            queued.set(queued.get() || self.device.queued() == 2);
            queued.get() && self.device.queued() == 1
        });
        self.device.tick();
    }

    /// Waits until the player's state (read directly, not from events) matches `done`.
    fn wait_until_player(&self, done: impl Fn(&PlayerState) -> bool) {
        let deadline = Instant::now() + WAIT;
        while !done(&self.player.get_player_state().unwrap()) {
            assert!(Instant::now() < deadline, "the player never got there");
            thread::yield_now();
        }
    }

    /// `last_error` of `id` in every `library:changed` that carried it, oldest first.
    fn announced_errors(&self, id: TrackId) -> Vec<Option<String>> {
        Self::parse::<LibraryChanged>(self.sink.payloads(LIBRARY_CHANGED))
            .into_iter()
            .flat_map(|changed| changed.changed)
            .filter(|track| track.id == id)
            .map(|track| track.last_error)
            .collect()
    }

    /// `(track_id, completed)` of every recorded play, oldest first.
    fn plays(&self) -> Vec<(TrackId, bool)> {
        self.db
            .with_conn(|conn| {
                let mut stmt = conn.prepare("SELECT track_id, completed FROM plays ORDER BY id")?;
                let rows = stmt.query_map([], |row| Ok((TrackId(row.get(0)?), row.get(1)?)))?;
                Ok(rows.collect::<Result<Vec<_>, _>>()?)
            })
            .unwrap()
    }

    fn last_error(&self, id: TrackId) -> Option<String> {
        TrackRepository::new(self.db.clone())
            .get(id)
            .unwrap()
            .unwrap()
            .last_error
    }

    fn parse<T: serde::de::DeserializeOwned>(payloads: Vec<Value>) -> Vec<T> {
        payloads
            .into_iter()
            .map(|payload| serde_json::from_value(payload).unwrap())
            .collect()
    }
}

fn is_playing(id: TrackId) -> impl Fn(&PlayerState) -> bool {
    move |state| state.playing && state.current == Some(id)
}

fn is_stopped(state: &PlayerState) -> bool {
    !state.playing
}

#[test]
fn play_context_emits_a_playing_state() {
    let h = Harness::new();
    let a = h.add("tone.wav", "Song A");

    let state = h.play(&[a], a);

    assert!(state.playing);
    assert_eq!(state.current, Some(a));
    assert_eq!(state.context_label.as_deref(), Some("All tracks"));
    let emitted = h.wait_state(is_playing(a));
    assert_eq!(emitted.duration_ms, 3_000);
}

#[test]
fn positions_arrive_four_times_per_second_of_fake_time() {
    let h = Harness::new();
    let a = h.add("tone.wav", "Song A");
    h.play(&[a], a);

    for _ in 0..4 {
        h.device.tick();
    }

    let expected: Vec<u64> = (1..=4).map(|n| n * INTERVAL_MS).collect();
    assert_eq!(h.wait_positions(4), expected);
}

#[test]
fn toggle_play_pauses_and_resumes_where_it_stopped() {
    let h = Harness::new();
    let a = h.add("tone.wav", "Song A");
    h.play(&[a], a);
    h.device.tick();
    let before = h.wait_positions(1)[0];

    let paused = h.player.toggle_play().unwrap();
    assert!(!paused.playing);
    h.wait_state(is_stopped);
    h.device.tick();
    h.device.tick();
    let resumed = h.player.toggle_play().unwrap();
    assert!(resumed.playing);
    h.device.tick();

    assert_eq!(h.wait_positions(2)[1], before + INTERVAL_MS);
}

#[test]
fn seek_updates_the_position() {
    let h = Harness::new();
    let a = h.add("tone-vbr.mp3", "Long");
    h.play(&[a], a);
    h.device.tick();
    h.wait_positions(1);

    let state = h.player.seek(2_000).unwrap();

    assert_eq!(state.position_ms, 2_000);
    let landed = h.wait_positions(2)[1];
    assert!(landed >= 2_000, "landed at {landed}");
}

#[test]
fn volume_and_mute_update_the_state_and_the_output() {
    let h = Harness::new();
    let a = h.add("tone-vbr.mp3", "Long");
    h.play(&[a], a);

    let state = h.player.set_volume(40).unwrap();
    assert_eq!(state.volume, 40);
    assert!(!state.muted);
    h.device.tick();
    assert_eq!(h.device.amplitude(), VolumeCurve::amplitude(40.0));

    let muted = h.player.toggle_mute().unwrap();
    assert!(muted.muted);
    assert_eq!(muted.volume, 40);
    h.device.tick();
    assert_eq!(h.device.amplitude(), 0.0);

    let unmuted = h.player.toggle_mute().unwrap();
    assert!(!unmuted.muted);
    h.device.tick();
    assert_eq!(h.device.amplitude(), VolumeCurve::amplitude(40.0));
}

#[test]
fn changing_the_volume_while_muted_unmutes() {
    let h = Harness::new();
    let a = h.add("tone-vbr.mp3", "Long");
    h.play(&[a], a);
    h.player.toggle_mute().unwrap();

    let state = h.player.set_volume(60).unwrap();
    assert_eq!(state.volume, 60);
    assert!(!state.muted);
    h.device.tick();
    assert_eq!(h.device.amplitude(), VolumeCurve::amplitude(60.0));
}

#[test]
fn a_volume_above_one_hundred_is_refused() {
    let h = Harness::new();
    let error = h.player.set_volume(101).unwrap_err();
    assert_eq!(error.code(), "invalid_input");
}

#[test]
fn a_truncated_track_in_the_middle_of_a_context_reports_an_error_and_moves_on() {
    let h = Harness::new();
    let first = h.add("tone.flac", "First");
    let broken = h.add("truncated.mp3", "Broken Song");
    let last = h.add("tone.wav", "Last");
    h.play(&[first, broken, last], first);

    h.tick_until_state(is_playing(last));

    let errors = h.errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].track_id, Some(broken));
    assert!(
        errors[0].message.starts_with("Couldn't play Broken Song: "),
        "{}",
        errors[0].message
    );
    assert!(h.last_error(broken).is_some());
    assert_eq!(h.last_error(first), None);
    assert_eq!(h.announced_errors(broken), vec![h.last_error(broken)]);
}

#[test]
fn three_failures_in_a_row_stop_playback() {
    let h = Harness::new();
    let broken: Vec<TrackId> = (1..=3)
        .map(|n| h.add("truncated.mp3", &format!("Broken {n}")))
        .collect();
    let good = h.add("tone.wav", "Good");
    let all = [broken.clone(), vec![good]].concat();
    h.play(&all, broken[0]);

    let stopped = h.tick_until_state(|state| !state.playing && h.errors().len() == 3);

    assert_eq!(stopped.current, Some(broken[2]));
    for _ in 0..4 {
        h.device.tick();
    }
    assert_eq!(h.errors().len(), 3);
    assert!(h.states().iter().all(|state| state.current != Some(good)));
    assert!(!h.player.get_player_state().unwrap().playing);
}

#[test]
fn a_track_played_to_the_end_is_recorded_as_a_completed_play() {
    let h = Harness::new();
    let a = h.add("tone.wav", "Song A");
    h.play(&[a], a);

    let stopped = h.tick_until_state(is_stopped);

    assert_eq!(stopped.current, Some(a));
    assert_eq!(h.plays(), vec![(a, true)]);
}

#[test]
fn a_recorded_play_reaches_the_ui_with_the_updated_track() {
    let h = Harness::new();
    let a = h.add("tone.wav", "Song A");
    h.play(&[a], a);

    h.tick_until_state(is_stopped);

    let events = h
        .sink
        .wait_until(LIBRARY_CHANGED, |events| !events.is_empty());
    let changed = Harness::parse::<LibraryChanged>(events).remove(0);
    assert_eq!(changed.changed.len(), 1);
    assert_eq!(changed.changed[0].id, a);
    assert_eq!(changed.changed[0].play_count, 1);
}

#[test]
fn a_skipped_play_is_announced_too_so_the_new_badge_can_clear() {
    let h = Harness::new();
    let a = h.add("tone-vbr.mp3", "Long");
    let b = h.add("tone.wav", "Song B");
    h.play(&[a, b], a);
    h.device.tick();
    h.wait_positions(1);

    h.player.next().unwrap();

    let events = h
        .sink
        .wait_until(LIBRARY_CHANGED, |events| !events.is_empty());
    let changed = Harness::parse::<LibraryChanged>(events).remove(0);
    assert_eq!(changed.changed[0].id, a);
    assert_eq!(changed.changed[0].play_count, 0);
}

#[test]
fn a_track_that_ends_clears_its_last_error() {
    let h = Harness::new();
    let a = h.add("tone.wav", "Song A");
    TrackRepository::new(h.db.clone())
        .set_last_error(a, Some("old failure"))
        .unwrap();
    h.play(&[a], a);

    h.tick_until_state(is_stopped);

    assert_eq!(h.last_error(a), None);
    assert_eq!(h.announced_errors(a).last(), Some(&None));
}

#[test]
fn a_finish_after_seeking_into_a_missing_tail_is_not_a_completed_play() {
    let h = Harness::new();
    let bytes = std::fs::read(fixture("tone.wav")).unwrap();
    std::fs::write(h.music.path().join("cut.wav"), &bytes[..bytes.len() / 2]).unwrap();
    let cut = h.insert("cut.wav", "Cut", 3_000);
    h.play(&[cut], cut);
    h.device.tick();
    h.wait_positions(1);

    h.player.seek(2_500).unwrap();

    h.wait_state(|state| !state.playing && state.position_ms == 0);
    assert_eq!(h.plays(), vec![(cut, false)]);
}

#[test]
fn clicking_the_current_row_moves_it_into_that_list_so_next_has_a_track() {
    let h = Harness::new();
    let a = h.add("tone.wav", "Song A");
    let b = h.add("tone-vbr.mp3", "Song B");
    // Started from a search with one match, as a saved session from 0.1.1 can hold.
    h.play(&[a], a);
    let view = PlayContext {
        kind: ContextKind::All,
        label: "All tracks".to_owned(),
        track_ids: vec![a, b],
    };

    let paused = h.player.toggle_play_in_context(view).unwrap();

    assert!(!paused.playing);
    assert_eq!(paused.current, Some(a));
    assert_eq!(paused.context_label.as_deref(), Some("All tracks"));
    assert_eq!(h.player.next().unwrap().current, Some(b));
}

#[test]
fn a_skipped_track_is_recorded_as_not_completed() {
    let h = Harness::new();
    let a = h.add("tone-vbr.mp3", "Long");
    let b = h.add("tone.wav", "Song B");
    h.play(&[a, b], a);
    h.device.tick();
    h.wait_positions(1);

    let state = h.player.next().unwrap();

    assert_eq!(state.current, Some(b));
    assert_eq!(h.plays(), vec![(a, false)]);
}

#[test]
fn a_missing_file_in_the_middle_of_a_context_is_skipped() {
    let h = Harness::new();
    let first = h.add("tone.flac", "First");
    let gone = h.add("tone.ogg", "Gone");
    let last = h.add("tone.wav", "Last");
    std::fs::remove_file(h.path_of("tone.ogg", "Gone")).unwrap();
    h.play(&[first, gone, last], first);

    h.tick_until_state(is_playing(last));

    assert!(h.errors().is_empty(), "{:?}", h.errors());
    assert!(h.states().iter().all(|state| state.current != Some(gone)));
    assert!(!h.player.get_queue().unwrap().then.contains(&gone));
}

#[test]
fn a_held_file_deleted_while_paused_is_skipped_quietly_at_the_next_play() {
    let h = Harness::new();
    let first = h.add("tone.flac", "First");
    let second = h.add("tone.wav", "Second");
    h.play(&[first, second], first);
    h.player.pause().unwrap();
    for _ in 0..OUTPUT_IDLE_RELEASE_TICKS {
        h.device.tick();
    }
    std::fs::remove_file(h.path_of("tone.flac", "First")).unwrap();

    h.player.play().unwrap();
    h.tick_until_state(is_playing(second));

    assert!(h.errors().is_empty(), "{:?}", h.errors());
    assert_eq!(h.last_error(first), None);
}

#[test]
fn deleted_files_do_not_count_toward_the_three_failures_that_stop_playback() {
    let h = Harness::new();
    let first = h.add("tone.flac", "First");
    let gone: Vec<TrackId> = (1..=3)
        .map(|n| h.add("tone.ogg", &format!("Gone {n}")))
        .collect();
    let last = h.add("tone.wav", "Last");
    h.play(&[vec![first], gone.clone(), vec![last]].concat(), first);
    for n in 1..=3 {
        std::fs::remove_file(h.path_of("tone.ogg", &format!("Gone {n}"))).unwrap();
    }

    h.tick_until_state(is_playing(last));

    assert!(h.errors().is_empty(), "{:?}", h.errors());
}

#[test]
fn a_missing_start_track_starts_the_next_present_one() {
    let h = Harness::new();
    let gone = h.add("tone.ogg", "Gone");
    let next = h.add("tone.wav", "Next");
    std::fs::remove_file(h.path_of("tone.ogg", "Gone")).unwrap();

    let state = h.play(&[gone, next], gone);

    assert_eq!(state.current, Some(next));
    assert!(state.playing);
}

#[test]
fn an_external_file_plays_alone_and_is_never_recorded() {
    let h = Harness::new();
    let a = h.add("tone.flac", "Library Song");
    h.play(&[a], a);

    let state = h.player.play_external(&fixture("tone.wav")).unwrap();

    assert_eq!(state.current, None);
    assert!(state.playing);
    assert_eq!(state.duration_ms, 3_000);
    h.tick_until_state(|state| !state.playing && state.current.is_none());
    assert_eq!(h.plays(), vec![]);
}

#[test]
fn play_with_nothing_held_starts_the_first_up_next_track() {
    let h = Harness::new();
    let a = h.add("tone.wav", "A");
    let b = h.add("tone.flac", "B");
    h.player.enqueue(vec![a, b]).unwrap();

    let state = h.player.play().unwrap();

    assert_eq!(state.current, Some(a));
    assert!(state.playing);
    assert_eq!(h.player.get_queue().unwrap().up_next, vec![b]);
}

#[test]
fn next_with_nothing_held_starts_the_first_up_next_track() {
    let h = Harness::new();
    let a = h.add("tone.wav", "A");
    h.player.play_next(vec![a]).unwrap();

    let state = h.player.next().unwrap();

    assert_eq!(state.current, Some(a));
    assert!(state.playing);
}

#[test]
fn an_external_path_that_is_not_an_absolute_audio_file_is_invalid_input() {
    let h = Harness::new();
    let not_audio = h.music.path().join("notes.txt");
    std::fs::write(&not_audio, b"text").unwrap();
    let paths = [
        PathBuf::from("tone.wav"),
        h.music.path().to_path_buf(),
        h.music.path().join("missing.wav"),
        not_audio,
    ];

    for path in paths {
        let result = h.player.play_external(&path);
        assert!(
            matches!(result, Err(AppError::InvalidInput(_))),
            "{}: {result:?}",
            path.display()
        );
    }
    assert!(!h.player.get_player_state().unwrap().playing);
}

#[test]
fn queue_commands_return_and_emit_the_queue() {
    let h = Harness::new();
    let a = h.add("tone.wav", "A");
    let b = h.add("tone.flac", "B");
    let c = h.add("tone.ogg", "C");
    h.play(&[a, b], a);

    let queue = h.player.play_next(vec![c]).unwrap();
    assert_eq!(queue.up_next, vec![c]);
    assert_eq!(queue.then, vec![b]);
    let moved = h.player.enqueue(vec![b]).unwrap();
    assert_eq!(moved.up_next, vec![c, b]);
    assert_eq!(h.player.move_up_next(1, 0).unwrap().up_next, vec![b, c]);
    assert_eq!(h.player.remove_up_next(0).unwrap().up_next, vec![c]);
    assert_eq!(h.player.clear_up_next().unwrap().up_next, vec![]);
    let jumped = h.player.jump_to(0).unwrap();
    assert_eq!(jumped.current, Some(b));
    assert!(h.sink.count(dropify_lib::constants::events::PLAYER_QUEUE) >= 5);
}

#[test]
fn an_index_out_of_range_is_invalid_input() {
    let h = Harness::new();
    assert_eq!(
        h.player.remove_up_next(3).unwrap_err().code(),
        "invalid_input"
    );
    assert_eq!(
        h.player.move_up_next(0, 1).unwrap_err().code(),
        "invalid_input"
    );
    assert_eq!(h.player.jump_to(9).unwrap_err().code(), "invalid_input");
}

#[test]
fn shuffle_and_repeat_update_the_state() {
    let h = Harness::new();
    assert!(h.player.set_shuffle(true).unwrap().shuffle);
    let repeats: Vec<_> = (0..3)
        .map(|_| h.player.cycle_repeat().unwrap().repeat)
        .collect();
    use dropify_lib::types::RepeatMode::{All, Off, One};
    assert_eq!(repeats, vec![All, One, Off]);
}

#[test]
fn set_repeat_sets_the_mode_in_one_state_event() {
    use dropify_lib::types::RepeatMode::{Off, One};
    let h = Harness::new();
    let before = h.sink.count(PLAYER_STATE);

    assert_eq!(h.player.set_repeat(One).unwrap().repeat, One);

    assert_eq!(h.sink.count(PLAYER_STATE), before + 1);
    assert_eq!(h.player.set_repeat(Off).unwrap().repeat, Off);
}

#[test]
fn a_state_without_a_database_gives_the_stored_error_from_player_commands() {
    let home = TempDir::new().unwrap();
    let paths = AppPaths::with_root(home.path());
    paths.ensure_dirs().unwrap();
    let state = AppState::new(
        paths.clone(),
        SettingsStore::load(&paths),
        EventEmitter::new(Arc::new(RecordingSink::default())),
        Err(AppError::Database("disk is read-only".to_owned())),
    );

    let error = state.player.service().err().unwrap();
    assert!(matches!(&error, AppError::Database(m) if m == "disk is read-only"));
}

#[test]
fn a_next_pressed_while_a_hand_over_is_unseen_plays_the_chosen_track() {
    let h = Harness::new();
    let a = h.add("tone.wav", "A");
    let b = h.add("tone.flac", "B");
    let c = h.add("tone.ogg", "C");
    h.play(&[a, b, c], a);
    // The listener stalls sending its first position, so the engine's later events, the
    // hand-over to B among them, wait unseen while Next is pressed.
    h.sink.hold(PLAYER_POSITION);
    h.tick_until_handed_over();

    let chosen = thread::scope(|scope| {
        let next = scope.spawn(|| h.player.next().unwrap());
        h.wait_until_player(|state| state.current == Some(b));
        h.sink.release();
        next.join().unwrap()
    });
    h.device.tick();
    h.device.tick();
    h.wait_positions(2);

    assert_eq!(chosen.current, Some(b));
    assert!(is_playing(b)(&h.player.get_player_state().unwrap()));
    assert!(h.states().iter().all(|state| state.current != Some(c)));
    assert_eq!(h.plays(), vec![(a, false)]);
}

#[test]
fn a_failure_announces_the_error_and_a_later_full_play_clears_it() {
    let h = Harness::new();
    let track = h.add("truncated.mp3", "Fixed Later");
    h.play(&[track], track);
    h.tick_until_state(is_stopped);
    assert!(h.announced_errors(track).last().unwrap().is_some());

    std::fs::copy(
        fixture("tone-cbr.mp3"),
        h.path_of("truncated.mp3", "Fixed Later"),
    )
    .unwrap();
    h.play(&[track], track);
    h.tick_until(|| h.announced_errors(track).last() == Some(&None));

    assert_eq!(h.last_error(track), None);
}

#[test]
fn failures_that_are_not_in_a_row_do_not_stop_playback() {
    let h = Harness::new();
    let first = h.add("truncated.mp3", "Broken 1");
    let good = h.add("tone.wav", "Good");
    let second = h.add("truncated.mp3", "Broken 2");
    let third = h.add("truncated.mp3", "Broken 3");
    let last = h.add("tone.flac", "Last");
    h.play(&[first, good, second, third, last], first);

    h.tick_until_state(is_playing(last));

    assert_eq!(h.errors().len(), 3);
}

#[test]
fn the_queue_names_the_held_track_when_only_missing_tracks_follow() {
    let h = Harness::new();
    let a = h.add("tone-vbr.mp3", "Long");
    let gone = h.add("tone.wav", "Gone");
    h.play(&[a, gone], a);
    std::fs::remove_file(h.path_of("tone.wav", "Gone")).unwrap();

    let state = h.player.next().unwrap();

    assert_eq!(state.current, Some(a));
    assert!(!state.playing);
    assert_eq!(h.player.get_queue().unwrap().current, Some(a));
}

#[test]
fn dropping_missing_tracks_for_the_preload_emits_the_queue() {
    let h = Harness::new();
    let a = h.add("tone-vbr.mp3", "Long");
    let gone = h.add("tone.wav", "Gone");
    h.play(&[a, gone], a);
    std::fs::remove_file(h.path_of("tone.wav", "Gone")).unwrap();
    let before = h.sink.count(PLAYER_QUEUE);

    h.player.cycle_repeat().unwrap();

    let queues = h.sink.payloads(PLAYER_QUEUE);
    assert_eq!(queues.len(), before + 1);
    assert_eq!(queues.last().unwrap()["then"], serde_json::json!([]));
}

#[test]
fn previous_restarts_after_three_seconds_and_goes_back_before() {
    let h = Harness::new();
    let a = h.add("tone.wav", "A");
    let b = h.add("tone-vbr.mp3", "Long");
    h.play(&[a, b], a);
    h.player.next().unwrap();
    for _ in 0..13 {
        h.device.tick();
    }
    h.wait_positions(13);

    let restarted = h.player.previous().unwrap();
    assert_eq!(restarted.current, Some(b));
    assert_eq!(restarted.position_ms, 0);

    let back = h.player.previous().unwrap();
    assert_eq!(back.current, Some(a));
    assert!(back.playing);
}

#[test]
fn pause_and_play_stop_and_start_the_held_track() {
    let h = Harness::new();
    let a = h.add("tone.wav", "A");
    h.play(&[a], a);

    assert!(!h.player.pause().unwrap().playing);
    h.device.tick();
    let resumed = h.player.play().unwrap();
    assert!(resumed.playing);
    h.device.tick();

    assert_eq!(h.wait_positions(1), vec![INTERVAL_MS]);
}

#[test]
fn jump_to_past_up_next_plays_from_the_rest_of_the_context() {
    let h = Harness::new();
    let a = h.add("tone.wav", "A");
    let b = h.add("tone.flac", "B");
    let c = h.add("tone.ogg", "C");
    h.play(&[a, b, c], a);
    h.player.enqueue(vec![a]).unwrap();

    let queue = h.player.jump_to(2).unwrap();

    assert_eq!(queue.current, Some(c));
    assert_eq!(h.player.get_player_state().unwrap().current, Some(c));
}

#[test]
fn a_lost_device_pauses_playback() {
    let h = Harness::new();
    let a = h.add("tone.wav", "A");
    h.play(&[a], a);
    h.device.tick();
    h.wait_positions(1);

    h.device.fail();
    h.device.tick();

    let paused = h.wait_state(is_stopped);
    assert_eq!(paused.current, Some(a));
}
