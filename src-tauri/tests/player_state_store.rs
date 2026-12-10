mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender};

use common::fixture;
use common::null_audio_output::NullAudioOutput;
use common::recording_sink::RecordingSink;
use dropify_lib::constants::timing::VOLUME_SAVE_DELAY_TICKS;
use dropify_lib::db::Database;
use dropify_lib::events::EventEmitter;
use dropify_lib::library::{SystemClock, TrackCatalog, TrackRepository};
use dropify_lib::metadata::CoverCache;
use dropify_lib::paths::AppPaths;
use dropify_lib::player::{PlayerDeps, PlayerService, PlayerStateStore, TrackDecoder};
use dropify_lib::settings::SettingsStore;
use dropify_lib::types::{
    AudioFormat, ContextKind, FileEntry, PlayContext, RepeatMode, SavedSession, Settings, TrackId,
    TrackMetadata,
};
use tempfile::TempDir;

const LONG_FIXTURE: &str = "tone-vbr.mp3";
const SAVED_POSITION_MS: u64 = 83_000;

/// A temp library with tracks that are copies of one long fixture; players on it share the
/// database, as two runs of the app do.
struct Library {
    _home: TempDir,
    music: TempDir,
    db: Arc<Database>,
    settings: Arc<SettingsStore>,
    paths: AppPaths,
    duration_ms: u64,
}

impl Library {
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
        Self {
            _home: home,
            music,
            db: Arc::new(Database::open_in_memory().unwrap()),
            settings,
            paths,
            duration_ms: TrackDecoder::probe(&fixture(LONG_FIXTURE))
                .unwrap()
                .duration_ms,
        }
    }

    fn add(&self, title: &str) -> TrackId {
        let rel_path = format!("{title}.mp3");
        std::fs::copy(fixture(LONG_FIXTURE), self.music.path().join(&rel_path)).unwrap();
        let entry = FileEntry {
            rel_path: rel_path.clone(),
            abs_path: self.music.path().join(&rel_path),
            size: 1,
            modified_at: 0,
            format: AudioFormat::from_extension("mp3").unwrap(),
        };
        let meta = TrackMetadata {
            title: Some(title.to_owned()),
            artist: None,
            album: None,
            duration_ms: self.duration_ms,
            bitrate: None,
            has_cover: false,
            guessed_title: None,
            guessed_artist: None,
        };
        TrackRepository::new(self.db.clone())
            .insert(&entry, &rel_path, &meta, 1_700_000_000)
            .unwrap()
    }

    fn remove_file(&self, title: &str) {
        std::fs::remove_file(self.music.path().join(format!("{title}.mp3"))).unwrap();
    }

    fn player(&self) -> PlayerService {
        self.player_with_ticks(crossbeam_channel::never())
    }

    /// A player whose autosave fires only on the given ticks.
    fn player_with_ticks(&self, ticks: Receiver<Instant>) -> PlayerService {
        self.player_with(ticks, crossbeam_channel::never())
    }

    /// A player whose autosave and volume save run only on the given ticks.
    fn player_with(
        &self,
        ticks: Receiver<Instant>,
        volume_ticks: Receiver<Instant>,
    ) -> PlayerService {
        let (output, _device) = NullAudioOutput::new();
        let covers = Arc::new(CoverCache::new(&self.paths.cache_dir().join("covers")));
        let mut deps = PlayerDeps::new(
            self.db.clone(),
            self.settings.clone(),
            EventEmitter::new(Arc::new(RecordingSink::default())),
            Arc::new(TrackCatalog::new(
                self.db.clone(),
                covers,
                Arc::new(SystemClock),
            )),
            Box::new(output),
        );
        deps.autosave_ticks = ticks;
        deps.volume_save_ticks = volume_ticks;
        PlayerService::start(deps)
    }

    /// A player whose volume save waits for the returned ticker, held paused on a saved
    /// session at volume 40, unmuted.
    fn paused_player_with_volume_ticks(&self) -> (PlayerService, Sender<Instant>) {
        let a = self.add("A");
        self.store()
            .save(&SavedSession {
                current_track_id: Some(a),
                context: Self::context(&[a]),
                up_next: Vec::new(),
                order: vec![a],
                ..saved_session(&[a, a, a])
            })
            .unwrap();
        let (ticker, ticks) = crossbeam_channel::bounded(0);
        let player = self.player_with(crossbeam_channel::never(), ticks);
        player.restore();
        assert!(!player.get_player_state().unwrap().playing);
        (player, ticker)
    }

    fn saved_volume(&self) -> (u8, bool) {
        let saved = self.store().load().expect("a saved session");
        (saved.volume, saved.muted)
    }

    fn store(&self) -> PlayerStateStore {
        PlayerStateStore::new(self.db.clone())
    }

    fn context(ids: &[TrackId]) -> PlayContext {
        PlayContext {
            kind: ContextKind::All,
            label: "All tracks".to_owned(),
            track_ids: ids.to_vec(),
        }
    }

    fn write_state_sql(&self, sql: &str) {
        self.db
            .with_conn(|conn| {
                conn.execute_batch(sql)?;
                Ok(())
            })
            .unwrap();
    }
}

fn saved_session(ids: &[TrackId]) -> SavedSession {
    SavedSession {
        current_track_id: Some(ids[0]),
        position_ms: SAVED_POSITION_MS,
        context: Library::context(ids),
        up_next: vec![ids[2]],
        order: ids.to_vec(),
        order_cursor: Some(0),
        shuffle: true,
        repeat: RepeatMode::All,
        volume: 40,
        muted: false,
    }
}

#[test]
fn a_saved_session_loads_back_the_same() {
    let lib = Library::new();
    let ids = [TrackId(1), TrackId(2), TrackId(3)];
    let saved = saved_session(&ids);

    lib.store().save(&saved).unwrap();

    assert_eq!(lib.store().load(), Some(saved));
}

#[test]
fn saving_again_replaces_the_session() {
    let lib = Library::new();
    let ids = [TrackId(1), TrackId(2), TrackId(3)];
    let newer = SavedSession {
        position_ms: 5_000,
        ..saved_session(&ids)
    };

    lib.store().save(&saved_session(&ids)).unwrap();
    lib.store().save(&newer).unwrap();

    assert_eq!(lib.store().load(), Some(newer));
}

#[test]
fn nothing_saved_loads_nothing() {
    assert_eq!(Library::new().store().load(), None);
}

#[test]
fn a_corrupt_row_is_ignored_and_the_player_starts_empty() {
    let lib = Library::new();
    lib.write_state_sql(
        "INSERT INTO player_state VALUES (1, 7, 100, 'not json', '[]', '[]', NULL, 0, '\"Off\"', 50, 0, 0)",
    );
    let player = lib.player();

    assert_eq!(lib.store().load(), None);
    player.restore();

    let state = player.get_player_state().unwrap();
    assert_eq!(state.current, None);
    assert!(!state.playing);
}

#[test]
fn restore_brings_back_the_session_paused() {
    let lib = Library::new();
    let (a, b, c) = (lib.add("A"), lib.add("B"), lib.add("C"));
    let first = lib.player();
    first.play_context(Library::context(&[a, b, c]), a).unwrap();
    first.enqueue(vec![c]).unwrap();
    first.set_shuffle(true).unwrap();
    first.cycle_repeat().unwrap();
    first.set_volume(40).unwrap();
    first.seek(SAVED_POSITION_MS).unwrap();
    first.save();
    drop(first);

    let second = lib.player();
    second.restore();

    let state = second.get_player_state().unwrap();
    assert_eq!(state.current, Some(a));
    assert!(!state.playing);
    assert_eq!(state.position_ms, SAVED_POSITION_MS);
    assert_eq!(state.volume, 40);
    assert!(!state.muted);
    assert!(state.shuffle);
    assert_eq!(state.repeat, RepeatMode::All);
    assert_eq!(state.context_label.as_deref(), Some("All tracks"));
    let queue = second.get_queue().unwrap();
    assert_eq!(queue.current, Some(a));
    assert_eq!(queue.up_next, vec![c]);
}

#[test]
fn a_restored_session_plays_from_its_position() {
    let lib = Library::new();
    let (a, b) = (lib.add("A"), lib.add("B"));
    let first = lib.player();
    first.play_context(Library::context(&[a, b]), a).unwrap();
    first.seek(SAVED_POSITION_MS).unwrap();
    first.save();
    drop(first);
    let second = lib.player();
    second.restore();

    let state = second.play().unwrap();

    assert!(state.playing);
    assert_eq!(state.position_ms, SAVED_POSITION_MS);
}

#[test]
fn a_saved_track_that_is_missing_restores_to_the_next_present_one_at_zero() {
    let lib = Library::new();
    let (a, b, c) = (lib.add("A"), lib.add("B"), lib.add("C"));
    let first = lib.player();
    first.play_context(Library::context(&[a, b, c]), a).unwrap();
    first.seek(SAVED_POSITION_MS).unwrap();
    first.save();
    drop(first);
    lib.remove_file("A");

    let second = lib.player();
    second.restore();

    let state = second.get_player_state().unwrap();
    assert_eq!(state.current, Some(b));
    assert_eq!(state.position_ms, 0);
    assert!(!state.playing);
}

#[test]
fn the_autosave_saves_only_while_playing() {
    let lib = Library::new();
    let a = lib.add("A");
    let player = lib.player();
    player.play_context(Library::context(&[a]), a).unwrap();
    player.seek(2_000).unwrap();

    player.save_if_playing();
    player.pause().unwrap();
    player.seek(9_000).unwrap();
    player.save_if_playing();

    assert_eq!(lib.store().load().unwrap().position_ms, 2_000);
}

/// R106: quit with no track keeps the volume and mute, and nothing else.
#[test]
fn quit_with_no_track_keeps_the_volume() {
    let lib = Library::new();
    let player = lib.player();
    player.set_volume(25).unwrap();
    player.toggle_mute().unwrap();

    player.save();
    drop(player);

    let saved = lib.store().load().expect("a saved row");
    assert_eq!(saved, SavedSession::volume_only(25, true));
    let next = lib.player();
    next.restore();
    let state = next.get_player_state().unwrap();
    assert_eq!((state.current, state.volume, state.muted), (None, 25, true));
}

const WAIT: Duration = Duration::from_secs(10);

/// Polls `done` until it holds; a safety net only, the waits are on the player's own work.
fn wait_for(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + WAIT;
    while !done() {
        assert!(Instant::now() < deadline, "never happened: {what}");
        std::thread::yield_now();
    }
}

#[test]
fn a_shuffled_queue_comes_back_in_the_same_order() {
    let lib = Library::new();
    let ids: Vec<TrackId> = ["A", "B", "C", "D", "E", "F"]
        .iter()
        .map(|title| lib.add(title))
        .collect();
    let first = lib.player();
    first.play_context(Library::context(&ids), ids[0]).unwrap();
    first.set_shuffle(true).unwrap();
    first.next().unwrap();
    first.next().unwrap();
    let before = first.get_queue().unwrap();
    first.save();
    drop(first);

    let second = lib.player();
    second.restore();

    let after = second.get_queue().unwrap();
    assert_eq!(after.current, before.current);
    assert_eq!(after.then, before.then);
    assert_eq!(before.then.len(), 3);
    let mut heard = Vec::new();
    for _ in 0..before.then.len() {
        heard.push(second.next().unwrap().current.unwrap());
    }
    assert_eq!(heard, before.then);
}

#[test]
fn nothing_present_leaves_nothing_current() {
    let lib = Library::new();
    let (a, b) = (lib.add("A"), lib.add("B"));
    let first = lib.player();
    first.play_context(Library::context(&[a, b]), a).unwrap();
    first.save();
    drop(first);
    lib.remove_file("A");
    lib.remove_file("B");

    let second = lib.player();
    second.restore();

    assert_eq!(second.get_player_state().unwrap().current, None);
    let queue = second.get_queue().unwrap();
    assert_eq!(queue.current, None);
    assert!(queue.then.is_empty());
}

#[test]
fn a_muted_session_restores_muted_at_its_volume() {
    let lib = Library::new();
    let a = lib.add("A");
    let first = lib.player();
    first.play_context(Library::context(&[a]), a).unwrap();
    first.set_volume(30).unwrap();
    first.toggle_mute().unwrap();
    first.save();
    drop(first);

    let second = lib.player();
    second.restore();

    let state = second.get_player_state().unwrap();
    assert!(state.muted);
    assert_eq!(state.volume, 30);
}

#[test]
fn a_missing_up_next_track_is_restored_as_saved() {
    let lib = Library::new();
    let (a, b) = (lib.add("A"), lib.add("B"));
    let first = lib.player();
    first.play_context(Library::context(&[a]), a).unwrap();
    first.enqueue(vec![b]).unwrap();
    first.save();
    drop(first);
    lib.remove_file("B");

    let second = lib.player();
    second.restore();

    assert_eq!(second.get_queue().unwrap().up_next, vec![b]);
}

#[test]
fn a_saved_volume_above_100_is_clamped() {
    let lib = Library::new();
    let a = lib.add("A");
    let saved = SavedSession {
        volume: 200,
        order: vec![a],
        order_cursor: Some(0),
        current_track_id: Some(a),
        context: Library::context(&[a]),
        up_next: Vec::new(),
        position_ms: 0,
        ..saved_session(&[a, a, a])
    };
    lib.store().save(&saved).unwrap();
    let player = lib.player();

    player.restore();

    assert_eq!(player.get_player_state().unwrap().volume, 100);
}

#[test]
fn the_autosave_fires_on_each_tick_and_stops_with_the_player() {
    let lib = Library::new();
    let a = lib.add("A");
    let (ticker, ticks) = crossbeam_channel::unbounded();
    let player = lib.player_with_ticks(ticks);
    player.play_context(Library::context(&[a]), a).unwrap();
    player.seek(2_000).unwrap();
    assert_eq!(lib.store().load(), None);

    ticker.send(Instant::now()).unwrap();
    wait_for("the tick saved the session", || {
        lib.store().load().is_some()
    });
    assert_eq!(lib.store().load().unwrap().position_ms, 2_000);

    drop(player);
    wait_for("the autosave thread ended", || {
        ticker.send(Instant::now()).is_err()
    });
}

/// Sends `count` volume-save ticks; each send returns once the saver has taken the tick.
fn tick(ticker: &Sender<Instant>, count: u32) {
    for _ in 0..count {
        ticker.send(Instant::now()).unwrap();
    }
}

#[test]
fn a_volume_change_while_paused_is_saved_after_the_delay() {
    let lib = Library::new();
    let (player, ticker) = lib.paused_player_with_volume_ticks();

    player.set_volume(70).unwrap();
    tick(&ticker, VOLUME_SAVE_DELAY_TICKS - 1);
    assert_eq!(lib.saved_volume(), (40, false), "not before the delay");
    tick(&ticker, 1);

    wait_for("the volume was saved", || lib.saved_volume() == (70, false));
}

#[test]
fn quick_volume_changes_are_saved_once_with_the_last_value() {
    let lib = Library::new();
    let (player, ticker) = lib.paused_player_with_volume_ticks();

    for volume in [10, 20, 30] {
        player.set_volume(volume).unwrap();
        tick(&ticker, VOLUME_SAVE_DELAY_TICKS - 1);
    }
    player.set_volume(55).unwrap();
    tick(&ticker, VOLUME_SAVE_DELAY_TICKS - 1);
    assert_eq!(
        lib.saved_volume(),
        (40, false),
        "each change restarts the delay"
    );
    tick(&ticker, 1);

    wait_for("the last volume was saved", || {
        lib.saved_volume() == (55, false)
    });
}

#[test]
fn a_mute_is_saved_after_the_delay_and_restored() {
    let lib = Library::new();
    let (player, ticker) = lib.paused_player_with_volume_ticks();

    player.toggle_mute().unwrap();
    tick(&ticker, VOLUME_SAVE_DELAY_TICKS);
    wait_for("the mute was saved", || lib.saved_volume() == (40, true));
    drop(player);

    let next = lib.player();
    next.restore();
    let state = next.get_player_state().unwrap();
    assert_eq!((state.volume, state.muted), (40, true));
}

#[test]
fn a_saved_volume_change_comes_back_on_the_next_start() {
    let lib = Library::new();
    let (player, ticker) = lib.paused_player_with_volume_ticks();
    player.set_volume(85).unwrap();
    tick(&ticker, VOLUME_SAVE_DELAY_TICKS);
    wait_for("the volume was saved", || lib.saved_volume() == (85, false));
    drop(player);

    let next = lib.player();
    next.restore();

    assert_eq!(next.get_player_state().unwrap().volume, 85);
}

/// R106: with nothing ever played, a volume change is still saved after the delay.
#[test]
fn a_volume_change_with_no_track_is_saved_and_restored() {
    let lib = Library::new();
    let (ticker, ticks) = crossbeam_channel::bounded(0);
    let player = lib.player_with(crossbeam_channel::never(), ticks);

    player.set_volume(60).unwrap();
    tick(&ticker, VOLUME_SAVE_DELAY_TICKS - 1);
    assert_eq!(lib.store().load(), None, "not before the delay");
    tick(&ticker, 1);
    wait_for("the volume was saved", || lib.store().load().is_some());
    drop(player);

    assert_eq!(lib.saved_volume(), (60, false));
    let next = lib.player();
    next.restore();
    let state = next.get_player_state().unwrap();
    assert_eq!(
        (state.current, state.volume, state.muted),
        (None, 60, false)
    );
}

#[test]
fn a_volume_only_save_keeps_the_saved_track_and_queue() {
    let lib = Library::new();
    let ids = [TrackId(1), TrackId(2), TrackId(3)];
    let session = saved_session(&ids);
    lib.store().save(&session).unwrap();

    lib.store().save_volume(90, true).unwrap();

    assert_eq!(
        lib.store().load(),
        Some(SavedSession {
            volume: 90,
            muted: true,
            ..session
        })
    );
}
