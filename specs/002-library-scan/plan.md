# Spec 002 Library Scan and Database: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dropify finds the audio files in the watched folder, stores them in the SQLite library database, and keeps the database in step with the disk: new files added, changed files re-read, removed files marked missing and restored by fingerprint, never touching the music (P2). The library shows at once from the database on start, then a background scan reconciles it.

**Architecture:** `Database` owns one `rusqlite::Connection` (WAL, foreign keys on) behind a `Mutex` and runs `Migrator` at start. `FolderWalker` lists candidate files (extensions, size, depth, hidden, symlinks, Opus-in-OGG skip). `Fingerprinter` computes size + hash of the first and last 64 KB. `LibraryScanner` diffs the walker's list against `TrackRepository` and asks a `TrackMetadataSource` trait for tags and duration of new or changed files; the production implementation is spec 003's `TagReader`, tests use a fake. `TrackMapper` builds `Track` values with the display-name rule. `LibraryService` is the facade used by commands: it loads tracks, runs scans on a background thread, and emits `library:*` and `folder:status` events through `EventEmitter`.

**Tech Stack:** Rust, `rusqlite` (feature `bundled`), `xxhash-rust` (xxh3 for fingerprints), `walkdir`, `tauri-plugin-dialog` (folder picker), `tempfile` (tests). Versions pinned in `src-tauri/Cargo.toml` when added, each at least two weeks old.

**Spec:** `specs/002-library-scan/spec.md` (constitution P2, P4, P5, P9, P10; ADR-0001, ADR-0006). Shared contract: `docs/design/interfaces.md`.

**Build order with spec 003:** Tasks 1-5 here, then spec 003 Tasks 1-4 (`TagReader` implements `TrackMetadataSource`), then Tasks 6-8 here.

## Global Constraints

- The scanner only reads files: no rename, move, delete or write under the watched folder (P2). A test asserts the fixture folder's file list, sizes and mtimes are unchanged after a scan.
- Tests use copies of `src-tauri/tests/fixtures/audio/` in a temp dir; never `~/Downloads/Telegram Desktop` (P2).
- Constants in `constants/limits.rs` (`MIN_AUDIO_BYTES = 100 * 1024`, `SCAN_MAX_DEPTH = 2`, `FINGERPRINT_CHUNK = 64 * 1024`, `MISSING_RETENTION_DAYS = 90`, `SCAN_PROGRESS_MAX_PER_SEC = 10`) and `constants/formats.rs` (`SUPPORTED_EXTENSIONS = ["mp3","m4a","flac","ogg","wav"]`). `LibraryScanner` takes a `ScanLimits` struct so tests can lower `MIN_AUDIO_BYTES` for the small fixtures.
- Only `Database` opens `library.db`; the UI never queries it (P5).
- Scans run off the main thread and never hold the database lock while reading audio files.
- Tests one file at a time: `cargo test --test <name> -- --test-threads=1`.

## Review Focus

1. **Rename versus delete-and-add:** a renamed file keeps its ID, overrides and (later) likes; two different files with the same fingerprint do not merge (Task 3, Task 5).
2. **Partial or growing files:** a file that changes size during a scan is skipped this round, not stored half-read (Task 5).
3. **Migration failure:** a failed migration rolls back and the app reports the error without touching the database further (Task 1).
4. **Lock contention:** a long scan does not block `list_tracks` or player commands (Task 6).
5. **Missing folder:** the app still starts and shows the "Choose folder…" screen (Task 6, Task 7).

---

### Task 1: Database and Migrator with 0001_init

**Files:**
- Create: `src-tauri/src/db/{mod.rs,database.rs,migrator.rs}`, `src-tauri/src/db/migrations/0001_init.sql`, `src-tauri/tests/db_migrator.rs`
- Modify: `src-tauri/src/app/app_state.rs`, `src-tauri/src/app/app_builder.rs`, `src-tauri/src/errors/app_error.rs` (`Database` variant from `rusqlite::Error`)

**Interfaces:**
- Produces: `Database::open(path: &Path) -> Result<Database, AppError>` (WAL, `foreign_keys = ON`, runs `Migrator`), `Database::open_in_memory()` (tests), `Database::with_conn<T>(&self, f: impl FnOnce(&Connection) -> Result<T, AppError>)`, `Database::with_tx<T>(...)`. `Migrator::run(conn, migrations: &[(u32, &str)])` applies each pending migration in its own transaction and records it in `schema_migrations`.
- `0001_init.sql`: `tracks` (columns of spec 002 table; `rel_path` unique; index on `fingerprint`; `missing_since` nullable), `overrides` (`track_id` primary key, FK `ON DELETE CASCADE`), `scans`, `schema_migrations`.

- [ ] **Step 1:** Write `tests/db_migrator.rs`: a fresh database gets version 1 and the four tables; running twice applies nothing new; a deliberately broken migration 2 leaves version 1 and returns `AppError::Database` (FR-002-12).
- [ ] **Step 2:** Run `cargo test --test db_migrator -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement `Database`, `Migrator`, `0001_init.sql` (embedded with `include_str!`). `AppBuilder` opens `data_dir()/library.db`; on failure it logs and shows the error screen instead of panicking.
- [ ] **Step 4:** Run: PASS. `pnpm lint:rust`: PASS.
- [ ] **Step 5:** Commit `feat(db): sqlite database and migrations`.

### Task 2: FolderWalker

**Files:**
- Create: `src-tauri/src/library/{mod.rs,folder_walker.rs}`, `src-tauri/src/types/{audio_format.rs,scan_limits.rs,file_entry.rs}`, `src-tauri/tests/folder_walker.rs`
- Modify: `src-tauri/src/constants/{limits.rs,formats.rs}`

**Interfaces:**
- Produces: `AudioFormat` (`Mp3 | M4a | Flac | OggVorbis | Wav`, with `from_extension`). `FileEntry { rel_path, abs_path, size, modified_at, format }`. `FolderWalker::new(root, ScanLimits).walk() -> Result<Vec<FileEntry>, AppError>`: case-insensitive extensions, depth up to `SCAN_MAX_DEPTH`, skips hidden files and folders, symlinks resolving outside the root, files under `min_bytes`, and `.ogg` files whose first page contains `OpusHead` (FR-002-2, FR-002-3).

- [ ] **Step 1:** Write `tests/folder_walker.rs` with a temp folder holding fixture copies: lists `tone-cbr.mp3`, `tone.m4a`, `tone.flac`, `tone.ogg`, `tone.wav`, `TONE.MP3` (upper case); skips `tone-opus.ogg`, `.hidden.mp3`, `notes.txt`, a file under the size limit, a file at depth 3, and a symlink to `/tmp` outside the root (AC-002-5).
- [ ] **Step 2:** Run alone: FAIL. Implement. Run: PASS.
- [ ] **Step 3:** Commit `feat(library): folder walker`.

### Task 3: Fingerprinter

**Files:**
- Create: `src-tauri/src/library/fingerprinter.rs`, `src-tauri/tests/fingerprinter.rs`

**Interfaces:**
- Produces: `Fingerprinter::fingerprint(path) -> Result<String, AppError>`: hex of `size` + xxh3-128 of the first and last `FINGERPRINT_CHUNK` bytes (whole file if smaller) (FR-002-4).

- [ ] **Step 1:** Tests: same content under two names gives the same fingerprint; changing one byte in the last 64 KB changes it; two different fixtures differ.
- [ ] **Step 2:** Run alone: FAIL. Implement. Run: PASS.
- [ ] **Step 3:** Commit `feat(library): file fingerprinter`.

### Task 4: TrackRepository and TrackMapper

**Files:**
- Create: `src-tauri/src/library/{track_repository.rs,track_mapper.rs,track_row.rs}`, `src-tauri/src/types/{track.rs,track_id.rs,name_source.rs,track_metadata.rs}`, `src-tauri/tests/track_repository.rs`, `src-tauri/tests/track_mapper.rs`

**Interfaces:**
- Produces: `TrackId`, `NameSource`, `Track` exactly as `docs/design/interfaces.md` (`liked` false and `play_count` 0 until specs 005 and 007 join their tables). `TrackMetadata { title, artist, album, duration_ms, bitrate, has_cover, guessed_title, guessed_artist }`. `TrackRepository`: `insert(FileEntry, fingerprint, TrackMetadata, now) -> TrackId`, `update_file(id, FileEntry, TrackMetadata)`, `find_by_rel_path`, `find_missing_by_fingerprint`, `mark_missing(ids, now)`, `restore(id, FileEntry, now)`, `purge_missing_older_than(cutoff) -> u32` (FR-002-7), `list_present() -> Vec<TrackRow>`, `get(id)`, `record_scan(ScanReport)`, `last_scan_at()`. `TrackMapper::to_track(row, now, previous_scan_at) -> Track` applies override, then tags, then guess, then file name, sets `title_source`/`artist_source`, `needs_tags` and `is_new` (FR-002-10; badge rule refined in spec 004).

- [ ] **Step 1:** Write `tests/track_repository.rs` (insert, find, mark missing hides from `list_present`, restore brings it back with the same ID, purge removes only rows missing longer than 90 days) and `tests/track_mapper.rs` (each of the four name sources wins in order; empty override fields fall through; `needs_tags` when title or artist is missing).
- [ ] **Step 2:** Run each alone: FAIL. Implement. Run each: PASS.
- [ ] **Step 3:** Commit `feat(library): track repository and mapper`.

### Task 5: LibraryScanner

**Files:**
- Create: `src-tauri/src/library/{library_scanner.rs,track_metadata_source.rs}`, `src-tauri/src/types/scan_report.rs`, `src-tauri/tests/library_scanner.rs`, `src-tauri/tests/common/fake_metadata_source.rs`

**Interfaces:**
- Produces: trait `TrackMetadataSource { fn read(&self, abs_path: &Path, file_name: &str) -> Result<TrackMetadata, AppError>; }`. `LibraryScanner::new(db, walker_factory, fingerprinter, metadata: Arc<dyn TrackMetadataSource>, limits)`. `scan(root, on_progress: impl Fn(u32, u32)) -> Result<ScanReport, AppError>`: unchanged (same size and mtime) files skipped; new files fingerprinted, matched against missing tracks (restore) or inserted; changed files re-read; vanished files marked missing; a file whose size changed between walk and read is skipped this round; old missing rows purged; one `scans` row written (FR-002-5 to FR-002-9).
- `ScanReport` exactly as `docs/design/interfaces.md`.

- [ ] **Step 1:** Write `tests/library_scanner.rs` on a temp copy of the fixtures, with the fake metadata source: first scan adds all supported files; second scan reports 0/0/0 and does not call the metadata source (AC-002-2 core part); moving a file out and rescanning marks it missing, moving it back restores the same `TrackId` with its override (AC-002-3); renaming a file keeps its `TrackId` and the list has one row (AC-002-4); after any scan the fixture folder's names, sizes and mtimes are unchanged (AC-002-8, P2); a scan of 1,000 generated small files (copies of `tone-cbr.mp3`) with the fake source finishes under 20 s and a repeat under 2 s (FR-002-9).
- [ ] **Step 2:** Run `cargo test --test library_scanner -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement `LibraryScanner` (database writes batched in one transaction per 200 files; metadata read outside the lock).
- [ ] **Step 4:** Run: PASS. Commit `feat(library): library scanner`.

### Task 6: LibraryService, commands and events

**Files:**
- Create: `src-tauri/src/library/library_service.rs`, `src-tauri/src/types/folder_status.rs`, `src-tauri/src/commands/library.rs`, `src-tauri/tests/library_service.rs`
- Modify: `src-tauri/src/app/{app_state.rs,app_builder.rs}`, `src-tauri/src/constants/events.rs`, `src-tauri/Cargo.toml` (`tauri-plugin-dialog`)

**Interfaces:**
- Consumes: spec 003's `TagReader` as the production `TrackMetadataSource`; `SettingsStore.watched_folder`.
- Produces: `LibraryService`: `start()` (load from DB, emit `library:changed`, then spawn a background scan), `list_tracks()`, `folder_status() -> FolderStatus` (path, exists, counts by format, last scan; `watching` filled by spec 004), `rescan() -> ScanReport`, `choose_folder(path)` (saves settings, clears nothing, scans the new folder). Commands `get_folder_status`, `choose_folder`, `rescan`, `list_tracks`. Events `library:changed`, `library:scan-progress` (throttled to 10 per second), `library:scan-finished`, `folder:status`.

- [ ] **Step 1:** Write `tests/library_service.rs` with a temp folder and a recording event sink: `start` emits `library:changed` from the database before `library:scan-finished`; a missing folder gives `FolderStatus.exists == false` and no scan (AC-002-6 core part); `choose_folder` to another temp folder scans it; progress events never exceed 10 per second.
- [ ] **Step 2:** Run alone: FAIL. Implement (`EventEmitter` gets a trait `EventSink` so the test can record events). Run: PASS.
- [ ] **Step 3:** Commit `feat(library): library service, commands and events`.

### Task 7: UI library store, folder box and Choose folder screen

**Files:**
- Create: `src/services/LibraryService.ts`, `src/state/useLibraryStore.ts`, `src/state/__tests__/useLibraryStore.test.ts`, `src/layout/FolderBox.tsx`, `src/views/ChooseFolderView.tsx`, `src/views/__tests__/ChooseFolderView.test.tsx`, `src/styles/folder-box.css`
- Modify: `src/layout/Sidebar.tsx`, `src/layout/AppShell.tsx`

**Interfaces:**
- Produces: `LibraryService` (`listTracks`, `folderStatus`, `rescan`, `chooseFolder`). `useLibraryStore` (`tracksById`, `order`, `folder`, `scanning`, applies `library:changed` add/update/remove). `FolderBox` shows path, track count, per-format counts, last scan time and a Rescan button that toasts "No new files" or "N new files" (FR-002-11). `ChooseFolderView` explains the folder is missing and opens the native picker (FR-002-1).

- [ ] **Step 1:** Write tests: the store applies add, update and remove; `ChooseFolderView` shows the missing path and calls `chooseFolder` with the picked path.
- [ ] **Step 2:** Run each alone: FAIL. Implement. Run each: PASS.
- [ ] **Step 3:** Commit `feat(ui): library store, folder box and choose-folder screen`.

### Task 8: Checks on the real folder (read-only)

- [ ] **Step 1:** Delete only Dropify's own test database (`rm ~/.local/share/dropify/library.db` after checking the path), run `pnpm dev` with the default folder: 68 tracks, folder box shows 56 MP3 and 12 M4A (AC-002-1). The Telegram folder is only read.
- [ ] **Step 2:** Restart: tracks appear before the scan finishes, scan reports 0 added, 0 updated, 0 missing (AC-002-2).
- [ ] **Step 3:** Set `watched_folder` in settings to a temp folder that does not exist: the Choose folder screen shows; pick a fixture copy folder: it scans (AC-002-6). Restore the setting.
- [ ] **Step 4:** AC-002-7 (no audio gap during a scan) is checked after spec 005 Task 4.
- [ ] **Step 5:** Record results in `tasks.md` Notes. Commit `docs(002): record real-folder checks`.

## Coverage

| AC | Task |
|---|---|
| AC-002-1 | 8 |
| AC-002-2 | 5, 6, 8 |
| AC-002-3 | 5 |
| AC-002-4 | 3, 5 |
| AC-002-5 | 2 |
| AC-002-6 | 6, 7, 8 |
| AC-002-7 | 8 (after spec 005) |
| AC-002-8 | 5 (all tests use temp copies) |

FR-002-1: Tasks 6, 7. FR-002-2, FR-002-3: Task 2. FR-002-4: Tasks 3, 5. FR-002-5, FR-002-6, FR-002-8, FR-002-9: Task 5. FR-002-7: Tasks 4, 5. FR-002-10: Task 4. FR-002-11: Task 7. FR-002-12: Task 1.
