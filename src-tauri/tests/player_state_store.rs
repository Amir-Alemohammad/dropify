mod common;

use std::sync::Arc;

use common::fixture;
use common::null_audio_output::NullAudioOutput;
use common::recording_sink::RecordingSink;
use dropify_lib::db::Database;
use dropify_lib::events::EventEmitter;
use dropify_lib::library::{TrackCatalog, TrackRepository};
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
        let (output, _device) = NullAudioOutput::new();
        let covers = Arc::new(CoverCache::new(&self.paths.cache_dir().join("covers")));
        PlayerService::start(PlayerDeps::new(
            self.db.clone(),
            self.settings.clone(),
            EventEmitter::new(Arc::new(RecordingSink::default())),
            Arc::new(TrackCatalog::new(self.db.clone(), covers)),
            Box::new(output),
        ))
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
        "INSERT INTO player_state VALUES (1, 7, 100, 'not json', '[]', 0, '\"Off\"', 50, 0, 0)",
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

#[test]
fn a_player_that_never_played_saves_nothing() {
    let lib = Library::new();
    let player = lib.player();

    player.save();

    assert_eq!(lib.store().load(), None);
}
