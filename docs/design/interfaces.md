# Shared interfaces

The contract every plan builds on: module and class names, shared types, commands, events, database, test layout and fixtures. A plan that needs a change here updates this file in the same commit.

## Rust core modules and classes (`src-tauri/src/`)

| Module | Classes (structs with `impl`) | Spec |
|---|---|---|
| `app/` | `AppState` (holds `Arc`s of all services), `AppBuilder` (wires services, registers commands) | 000 |
| `errors/` | `AppError` (enum, `thiserror`, serialises as `{ code, message }`) | 000 |
| `events/` | `EventEmitter` (wraps `AppHandle::emit`), event name constants in `constants/events.rs` | 000 |
| `settings/` | `SettingsStore` (TOML at `$XDG_CONFIG_HOME/dropify/settings.toml`) | 000, 009 |
| `paths/` | `AppPaths` (data, config, state, cache folders from XDG) | 000 |
| `db/` | `Database` (one `rusqlite::Connection` behind a `Mutex`), `Migrator`, `migrations/NNNN_name.sql` | 002 |
| `library/` | `TrackRepository` (queries), `TrackMapper` (row to `Track`, display-name rule), `LibraryScanner`, `FolderWalker`, `Fingerprinter`, `LibraryService` (facade used by commands) | 002, 006 |
| `library/` (added by 002/003) | `ScanGate` (one scan or one exclusive edit at a time; `run_or_join`, `run_after_current`, `run_exclusive`), `ScanRunner` (one scan plus its events), `TrackCatalog` (present tracks as `Track`/`TrackDetails`), `TrackEditor` (save and reset overrides, inside `run_exclusive`), `TrackFileWriter` (write into the file, refresh file facts and the cover), `TrackFileCheck` (the file at a track's path is still that track's file), `KnownArtistsSync` and `GuessRefresher` (known artists and the guesses that depend on them), `OverrideRepository`, `FolderStatusReader`, `MissingPool`, `ProgressThrottle`, `Clock`/`SystemClock` (unix seconds), `TickClock`/`SystemTickClock` (milliseconds for throttling) | 002, 003 |
| `metadata/` | `TagReader`, `TagWriter`, `NameParser`, `JunkTagFilter`, `CoverCache`, `KnownArtists` | 003 |
| `metadata/` (added by 003) | `TagFieldWriter` (title and artist into the file's own tag type, read strictly), `TagBackup` (synced copy plus a `.path` sidecar naming the original), `TagBackupOrphans` (logs copies a crash left, at startup; never restores), `WriteVerifier` trait and `ReadBackVerifier` (re-read plus `FirstPacketDecoder`), `TrimmedFile` (an MP3 read without its ID3v1 tail), `LegacyTextRepair` (windows-1256 mojibake), `DurationProbe` | 003 |
| `watcher/` | `FolderWatcher`, `DownloadSettler`, `NewTrackAnnouncer` | 004 |
| `player/` | `PlayerService` (facade, owns state), `PlayQueue`, `ShuffleOrder`, `AudioEngine` (rodio sink, own thread), `TrackDecoder` (symphonia source), `PlayerStateStore` (save and restore), `PlayHistory` | 005 |
| `playlists/` | `PlaylistRepository`, `LikeRepository`, `PlaylistService` | 007 |
| `search/` | `TextNormalizer` (also used by `KnownArtists` and artist grouping) | 006 |
| `desktop/` | `MprisBridge`, `TrayMenu`, `DesktopNotifier`, `NowPlayingObserver`, `SuspendInhibitor`, `WindowLifecycle` | 009 |
| `commands/` | one file per feature: `app.rs`, `library.rs`, `tags.rs`, `player.rs`, `playlists.rs`, `settings.rs` (thin: parse args, call a service, map errors) | all |
| `types/` | shared structs and enums below, each deriving `Serialize`, `Deserialize`, `ts_rs::TS` | all |
| `constants/` | `paths.rs`, `limits.rs`, `formats.rs`, `events.rs`, `timing.rs`; added by 002/003: `db.rs`, `logging.rs`, `name_rules.rs`, `junk_tags.rs`, `text_normalization.rs`, `text_repair.rs`, `tag_writing.rs`, `settings.rs` | all |

Rules (P9): `main.rs` only calls `dropify_lib::run()`. `lib.rs` only declares modules and calls `AppBuilder`. Services depend on traits where a test needs a fake (`AudioOutput`, `Clock`, `FileSystem` only where needed), not everywhere.

## UI (`src/`)

| Folder | Contents |
|---|---|
| `services/` | `TauriBridge` (single wrapper over `invoke` and `listen`), `LibraryService`, `TagService`, `PlayerService`, `PlaylistService`, `SettingsService` |
| `state/` | `useLibraryStore`, `usePlayerStore`, `usePlaylistStore`, `useUiStore` (Zustand stores fed by events) |
| `layout/` | `AppShell`, `Sidebar`, `ViewHeader`, `PlayerBar`, `QueueDrawer` |
| `views/` | `TracksView` (All, Recent, Liked, NeedsTags, Artist, Playlist, all from one component with a `ViewSpec`), `ArtistsView`, `SettingsView`, `ChooseFolderView` |
| `components/` | `TrackRow`, `TrackList`, `Cover`, `Icon`, `Badge`, `ContextMenu`, `TagEditorDialog`, `ConfirmInline`, `Toast`, `SeekBar`, `VolumeSlider` |
| `types/` | `generated/` (from `ts-rs`), `view.ts` (`ViewSpec`), `ui.ts` |
| `constants/` | `views.ts`, `sort.ts`, `shortcuts.ts`, `labels.ts` |
| `utils/` | `formatDuration.ts`, `formatDate.ts`, `coverGradient.ts`, `initials.ts` |
| `styles/` | `tokens.css`, `base.css`, `fonts.css`, one CSS file per component |

State library: Zustand (small, no boilerplate). The UI never holds library or player state of its own beyond what events deliver (P5).

## Shared types (`src-tauri/src/types/`, generated to `src/types/generated/`)

```rust
pub struct TrackId(pub i64);

pub enum NameSource { Override, Tags, Guess, FileName }

pub struct Track {
    pub id: TrackId,
    pub rel_path: String,          // relative to the watched folder
    pub file_name: String,         // raw file name
    pub format: AudioFormat,       // Mp3 | M4a | Flac | OggVorbis | Wav
    pub duration_ms: u64,
    pub title: Option<String>,     // display title after the rule
    pub title_source: NameSource,
    pub artist: Option<String>,    // display artist after the rule
    pub artist_source: NameSource,
    pub album: Option<String>,
    pub cover_path: Option<String>,// absolute path in the cover cache
    pub first_seen_at: i64,        // unix seconds
    pub is_new: bool,
    pub needs_tags: bool,
    pub liked: bool,
    pub play_count: u32,
    pub last_error: Option<String>,
}

pub enum ContextKind { All, Recent, Liked, NeedsTags, Artist { name: String }, Playlist { id: i64 }, Search { query: String } }

pub struct PlayContext { pub kind: ContextKind, pub label: String, pub track_ids: Vec<TrackId> }

pub enum RepeatMode { Off, All, One }

pub struct PlayerState {
    pub current: Option<TrackId>,
    pub playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub volume: u8,                // 0-100
    pub muted: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub context_label: Option<String>,
}

pub struct QueueSnapshot { pub current: Option<TrackId>, pub up_next: Vec<TrackId>, pub then: Vec<TrackId>, pub then_total: u32 }

pub struct Playlist { pub id: i64, pub name: String, pub track_ids: Vec<TrackId>, pub position: u32 }

pub struct ScanReport { pub added: u32, pub updated: u32, pub missing: u32, pub restored: u32, pub total: u32, pub finished_at: i64 }

pub struct FolderStatus { pub path: String, pub exists: bool, pub watching: bool, pub watch_error: Option<String>, pub counts_by_format: Vec<(AudioFormat, u32)>, pub last_scan_at: Option<i64> }

pub struct TagEdit { pub track_id: TrackId, pub title: Option<String>, pub artist: Option<String>, pub write_to_file: bool, pub file_title: Option<String>, pub file_artist: Option<String> }  // file_* = displayed values written into the file

pub enum ThemeChoice { System, Light, Dark }

pub struct Settings {
    pub watched_folder: String,
    pub theme: ThemeChoice,
    pub keep_playing_when_closed: bool,   // default true
    pub notify_new_downloads: bool,       // default true
    pub notify_now_playing: bool,         // default false
    pub show_tray_icon: bool,             // default true
    pub inhibit_suspend: bool,            // default true
    pub ui: UiPrefs,                      // spec 006; also restores the view after the WebView is recreated (spec 009)
}

pub struct UiPrefs { pub last_view: String, pub sort_by_view: HashMap<String, String>, pub scroll_by_view: HashMap<String, u32> }

pub struct AppErrorPayload { pub code: String, pub message: String }

// Added by specs 002 and 003
pub struct LibraryChanged { pub changed: Vec<Track>, pub removed: Vec<TrackId> }   // library:changed
pub struct ScanProgress { pub seen: u32, pub read: u32 }                           // library:scan-progress: files found, files handled

pub struct TrackDetails {
    pub track: Track,
    pub abs_path: String,          // watched folder + rel_path
    pub size: u64,                 // bytes
    pub bitrate: Option<u32>,      // kbit/s
    pub tag_title: Option<String>,
    pub tag_artist: Option<String>,
    pub guessed_title: Option<String>,
    pub guessed_artist: Option<String>,
    pub override_title: Option<String>,
    pub override_artist: Option<String>,
}
```

`AppError::TagWrite` messages read "Couldn't save into the file: <reason>. Your change is saved in Dropify." (the override is always kept).

Convention for generated types: `#[ts(export, export_to = "../../src/types/generated/")]` on each shared type; ts-rs writes them through its auto-generated `export_bindings_*` tests (`pnpm types`). `pnpm types:check` regenerates and fails on any diff, and runs inside `pnpm lint:rust`. `TS_RS_LARGE_INT = "number"` is set in the repo-root `.cargo/config.toml`, so `i64`/`u64` fields become `number` in TypeScript (not `bigint`).

## Commands (UI to core)

All commands use `#[tauri::command(rename_all = "snake_case")]`. UI services pass snake_case argument keys matching the Args column (for example `{ settings }`, `{ position_ms: 1200 }`).

| Command | Args | Returns | Spec |
|---|---|---|---|
| `app_version` | — | `String` | 000 |
| `get_settings` / `update_settings` | — / `Settings` | `Settings` (`update_settings` refuses a different `watched_folder` with `invalid_input`: only `choose_folder` switches it, through the scan gate, R33; it also keeps the stored `ui`, which only `update_ui_prefs` changes) | 000, 009 |
| `get_folder_status` | — | `FolderStatus` | 002 |
| `choose_folder` | `path: String` | `FolderStatus` | 002 |
| `rescan` | — | `ScanReport` | 002 |
| `list_tracks` | — | `Vec<Track>` (all present tracks) | 002 |
| `get_track_details` | `id` | `TrackDetails` (shape above) | 003, 006 |
| `save_tag_edit` | `TagEdit` | `Track` | 003 |
| `reset_tag_edit` | `id` | `Track` | 003 |
| `show_in_folder` | `id` | `()` | 006 |
| `update_ui_prefs` | `ui: UiPrefs` | `Settings` | 006 |
| `play_context` | `PlayContext`, `start: TrackId` | `PlayerState` | 005 |
| `toggle_play` `play` `pause` `next` `previous` | — | `PlayerState` | 005 |
| `seek` | `position_ms` | `PlayerState` | 005 |
| `set_volume` `toggle_mute` `set_shuffle` `cycle_repeat` | `volume: u8` (0-100, higher is `invalid_input`; changing it while muted unmutes) / — / `shuffle: bool` / — | `PlayerState` | 005 |
| `play_next` `enqueue` | `ids: Vec<TrackId>` | `QueueSnapshot` | 005 |
| `remove_up_next` `move_up_next` `clear_up_next` `jump_to` | `index` / `from`, `to` / — / `index` (an index out of range is `invalid_input`) | `QueueSnapshot` | 005, 008 |
| `get_player_state` `get_queue` | — | `PlayerState` / `QueueSnapshot` | 005, 008 |
| `toggle_like` | `id` | `Track` | 007 |
| `list_playlists` | — | `Vec<Playlist>` | 007 |
| `create_playlist` `rename_playlist` `delete_playlist` | `name` / `id`, `name` / `id` | `Playlist` / `Playlist` / `()` | 007 |
| `add_to_playlist` | `playlist_id`, `ids`, `allow_duplicates` | `AddResult { added, skipped_duplicates }` | 007 |
| `remove_from_playlist` `move_in_playlist` `move_playlist` | `playlist_id`, `index` / `playlist_id`, `from`, `to` / `from`, `to` (indexes count present tracks; `move_playlist` counts sidebar positions) | `Playlist` | 007 |
| `quit_app` | — | `()` | 009 |
| `take_pending_notice` | — | `Option<String>` | 010 |

## Events (core to UI)

| Event | Payload | When |
|---|---|---|
| `library:changed` | `LibraryChanged { changed, removed }`: `Vec<Track>` changed or added, `Vec<TrackId>` removed | after scan (only when something changed), watcher, tag edit (with any track whose guess the edit changed), like, whenever the player sets or clears a track's `last_error` (`changed: [that Track]`, mapped by the library's `TrackCatalog`, R65), and after a recorded play (R94, so the "new" badge clears) |
| `library:scan-progress` | `ScanProgress { seen, read }` | during scan, at most 10 per second |
| `library:scan-finished` | `ScanReport` | scan done |
| `library:new-tracks` | `NewTracks { tracks: Vec<Track> }` (grouped over 10 s) | watcher found settled new files |
| `folder:status` | `FolderStatus` | watcher starts, fails, recovers |
| `player:state` | `PlayerState` | any change except position |
| `player:position` | `PlayerPosition { position_ms }` | 4 per second while playing |
| `player:queue` | `QueueSnapshot` | queue changes |
| `player:error` | `PlayerError { track_id, message }`: `track_id` is `None` for a file outside the library; `message` is "Couldn't play <title>: <reason>" | a track failed to play; the track's `last_error` is stored at the same time and announced with `library:changed` (R65), so the UI marks the track from that event, not from this one |
| `playlists:changed` | `Vec<Playlist>` | any playlist change |
| `settings:changed` | `Settings` | settings changed |

## Database

`$XDG_DATA_HOME/dropify/library.db`, WAL mode, foreign keys on. Caches (spec 003): covers in `$XDG_CACHE_HOME/dropify/covers/<fingerprint>.jpg`; tag-write backups in `$XDG_CACHE_HOME/dropify/tag-backup/<file name>.<timestamp>.<n>` with `<copy>.path` naming the original (both deleted after a good write; a leftover is logged at startup and kept). Tables as in spec 002. Migrations:
`0001_init.sql` (tracks, overrides, scans, schema_migrations) in spec 002; `0002_plays.sql` (`plays(track_id, played_at, completed)`, plus `tracks.last_error`) and `0003_player_state.sql` in spec 005; `0004_playlists_likes.sql` in spec 007 (R53: numbers follow build order, because the migrator applies only versions above the highest applied). `Track.play_count` counts completed plays; `Track.last_error` is the short reason of the last failed play. It is cleared when the track reaches its end, whether it was heard all the way or reached by a seek (or by a restored start past the end). A failed track is never recorded as a play, however much of it was heard before it failed. After three failures in a row stop playback, Play loads the last failed track again. Only `Database` opens the file.

## Tests and fixtures (P10)

- Rust: integration tests, one file per class or feature, in `src-tauri/tests/<name>.rs`, run with `cargo test --test <name> -- --test-threads=1`. Shared helpers in `src-tauri/tests/common/mod.rs`.
- UI: `src/**/__tests__/<Name>.test.ts(x)`, run one file at a time with `pnpm vitest run <file> --no-file-parallelism` (there is no `test:ui` script). Default environment is happy-dom.
- Audio fixtures: generated by `scripts/make-fixtures.sh` with `ffmpeg` (installed) into `src-tauri/tests/fixtures/audio/`: 3-second sine tones (except `tone-vbr.mp3`, 150 s, under 1 MB, for seek tests) in MP3 (CBR and VBR), M4A (AAC), FLAC, OGG Vorbis, WAV, OGG Opus (must be skipped); tagged and untagged variants; one M4A with cover art; one truncated file. Other files are under 100 KB each and committed. Note: the scanner's 100 KB minimum (FR-002-2) is a constant overridable in tests.
- No test ever reads or writes the owner's real `~/Downloads/Telegram Desktop` (P2). Manual checks on the real folder only read it.
- System tools needed for manual checks: `playerctl` and `pv` (not installed; install task in spec 000), `ffprobe` and `mpv` (installed).
- System libraries for building on Ubuntu 24.04: `libwebkit2gtk-4.1-dev`, `librsvg2-dev`, `libayatana-appindicator3-dev`, `build-essential` (installed); `libasound2-dev` (not installed; install task in spec 000).

## Additions recorded from the plans (2026-12-02)

Internal pieces the plans add. They do not cross to the UI unless noted.

| Spec | Addition | Where |
|---|---|---|
| 000 | `Logger` (writes `<state_dir>/dropify.YYYY-MM-DD.log`; constants in `constants/logging.rs`), `LoggerGuard`; `SettingsFile` (TOML read/write for `SettingsStore`); `EventSink` trait behind `EventEmitter` (landed here, not in spec 002) | `app/`, `settings/`, `events/` |
| 001 | `ThemeController`, `BidiText` (UI) | `src/services/`, `src/components/` |
| 002 | `TrackMetadataSource` trait (implemented by `TagReader`, faked in tests), `TrackMetadata`, `FileEntry`, `ScanLimits`, `TrackRow`, `OverrideRepository` | `library/` |
| 002, 003 | Build order is interleaved: 002 Tasks 1-5, 003 Tasks 1-4, 002 Tasks 6-8, 003 Tasks 5-8. `LibraryScanner` calls `CoverCache::ensure` after reading a file. | — |
| 002, 003 | Final fix wave: `ScanGate` serialises scans and edits; `TrackFileWriter` refuses a file whose stamp and fingerprint no longer match its row; a scan re-caches a missing cover for an unchanged track; known-artist changes re-guess stored names without reading files; the UI shows `LibraryData.loadError` (FR-002-12). | `library/`, `metadata/`, `src/` |
| 003 | `TextNormalizer` is created here (in `search/`) because `KnownArtists` needs it; spec 006 extends it and adds a TypeScript twin tested against `docs/design/normalization-cases.json`. `DurationProbe`, `GuessedName`. | `search/`, `metadata/` |
| 004 | Watcher: `FolderWatcher` (notify `=8.2.0`, notify-debouncer-full `=0.7.0`), `WatchHealth`, `WatchTiming`, `FolderWatchController`, `FolderChooser`; `PendingDownloads` (shared set of files still being written, skipped by the scanner); `LibraryService::scan_for_watcher` (reuses spec 002's missing/restore logic, R92); `WindowFocus` trait (`AlwaysFocused`; `TauriWindowFocus` in `desktop/`, replaced in 009 by `WindowLifecycle`); `NewTrackNotifier` trait with `NoopNewTrackNotifier` (spec 009 implements it: `DesktopNotifier`); `Id3v2Prefix`/`OffsetSource` (the decoder skips the ID3v2 tag before decoding, R104); volume-only `player_state` save (`PlayerStateStore::save_volume`, R105/R106); `IGNORED_TEMP_PATTERNS`; reuses `TickClock` | `watcher/`, `desktop/`, `player/`, `constants/` |
| 005 | `EngineCommand`, `EngineEvent` (every `Load` is answered with `Loaded`, so the player drops events about an older track), `SavedSession`, `DecodedInfo`, `PreviousAction`, `LocatedTrack`; `AudioOutput` trait (real and silent); `volume_curve.rs`; `PlayerService::play_external(path)` (used by spec 010; plays alone, never stored or recorded, `PlayerState.current` is `None`); `PlayHistory`; `ServiceHandle<S>` replaces `LibraryHandle` for every service that needs the database (R28) | `player/`, `types/`, `app/` |
| 006 | `Settings.ui` (`UiPrefs`, above, crosses to the UI); `FileManager` for "Show in folder" | `types/`, `desktop/` |
| 007 | `AddResult` (crosses to the UI), `PLAYLIST_NAME_MAX`; `useRowReorder` hook | `types/`, `constants/`, `src/hooks/` |
| 008 | `WindowTitle` | `desktop/` |
| 009 | `ClosePolicy` (`CloseAction` in `types/`), `HideState`, `WindowLifecycle` (implements `WindowFocus`; `show()` re-creates the window from `tauri.conf.json`), `AppQuitter` in `app/` (the one quit path: saves the session, then exits), `CoreEvent::WindowCreated` (re-shows the title), single instance through `tauri-plugin-single-instance` `=2.5.5`, `MprisBridge` (mpris-server `=0.10.0` on the zbus 5 already in the tree; bus name `org.mpris.MediaPlayer2.dropify`) `CoreEventHub` (the one event-sink decorator: parses `player:state`/`player:position`/`library:changed` once into `CoreEvent` in `types/` and queues it to each registered `CoreObserver` on its own `ObserverThread`; `TitleObserver` and `MprisObserver` are observers, and Tasks 3 and 5 register theirs on it, R113), `TrayMenu` (tray icon via the tauri `tray-icon` feature; `TrayCommands`, `TrayObserver`, `TrayPlanner`, `TrayIconImage`; installed or removed live from `show_tray_icon`), `MprisInterface`, `MprisActions` over the `MprisPlayer` trait, `MprisPublisher` over `MprisSignals`, `PlayerService::set_repeat`, `MprisApp` (Raise/Quit), `MprisStateView`, `MprisPropertyCache`, `SeekDetector`, `MprisMetadataMapper`, `LibraryChanged::touches`, `NotificationText` (new-download and now-playing texts, `NotificationMessage` in `types/`), `NotificationSender` trait with `FreedesktopNotifications` (notify-rust `=4.18.2` on the same zbus 5, own `dropify-notifications` thread), `DesktopNotifier` (implements `NewTrackNotifier`), `NowPlayingObserver` (hub observer, `notify_now_playing` and window not focused), `CoreEvent::SettingsChanged` (published by a settings listener so observers re-read the settings, R112), `SuspendInhibitor` behind a `SuspendBackend` trait (`InhibitHandle`, `InhibitState` in `types/`) driven by `SuspendObserver`; `DbusSuspendBackend` = `GnomeSessionInhibit` (flag 4) with `LogindInhibit` fallback (zbus `=5.19.0`), released by `AppQuitter::shut_down`. View and scroll restore uses `Settings.ui`, no extra commands. | `desktop/` |
| 010 | `OpenFileHandler`; scripts `set-version.mjs`, `check-bundle-config.mjs`, `measure-memory.sh` | `desktop/`, `scripts/` |

Extra crates named by the plans: `xxhash-rust`, `walkdir`, `image`, `regex`, `unicode-normalization`, `directories`, `tauri-plugin-dialog`, `tauri-plugin-single-instance`, `tauri-plugin-notification`, `zbus`; UI: `@tanstack/react-virtual`.
