# Spec 004 Folder Watcher: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** New songs downloaded by Telegram Desktop appear in Dropify on their own, only after the download has finished, marked "New", announced in the UI (grouped) and by a desktop notification when the window is not focused, without ever disturbing playback.

**Architecture:** `FolderWatcher` owns a `notify-debouncer-full` debouncer on the watched folder (recursive to the scan depth of spec 002) running on its own thread. Raw events go to `DownloadSettler`, which tracks candidate paths and only releases a path when its size has been stable for 3 s and `TrackDecoder::probe` (spec 005) succeeds; it gives up after 10 minutes. Settled and removed paths are handed to `LibraryScanner` (spec 002) through a single-file entry point (`scan_one` / `mark_missing_path`), so the watcher never duplicates scan logic. `NewTrackAnnouncer` collects new track IDs for 10 s and emits one `library:new-tracks` event, and asks `Notifier` (spec 009) to notify when the window is unfocused and the setting is on. Watcher health is published as `folder:status`. If inotify fails (limit reached, folder gone), the watcher switches to a 60 s polling rescan and keeps retrying.

**Tech Stack:** Rust, `notify` 6+, `notify-debouncer-full`, `std::thread` + `crossbeam-channel`, `tracing`. UI: React + Zustand (`useLibraryStore`, `useUiStore`), `Toast` component.

**Spec:** `specs/004-folder-watcher/spec.md` (constitution P2, P4, P5, P7, P10; ADR-0001, ADR-0004, ADR-0006). Contract: `docs/design/interfaces.md`.

## Global Constraints

- Settle rule constants in `src-tauri/src/constants/timing.rs`: `SETTLE_STABLE_FOR = 3 s`, `SETTLE_GIVE_UP_AFTER = 10 min`, `NEW_TRACKS_GROUP_WINDOW = 10 s`, `POLL_FALLBACK_INTERVAL = 60 s`, `NEW_BADGE_MAX_AGE = 7 days`. Tests inject a fake `Clock` so they never sleep for real seconds.
- The watcher only reads files (P2). It never opens a file for writing, never renames or deletes.
- Ignored paths: hidden files, unsupported extensions (`constants/formats.rs`), files under the 100 KB minimum (FR-002-2), and any temporary names found in Task 1.
- One responsibility per class (P9): `FolderWatcher` (OS events + health), `DownloadSettler` (settle state machine), `NewTrackAnnouncer` (grouping + notify). No business logic in commands.
- "New" is computed by `TrackMapper` from `first_seen_at` vs the previous session's last scan (`scans` table) and whether the track has a completed play (`plays`, spec 005) and its age (FR-004-5). No new column.
- Tests use temporary folders (`tempfile`) and fixtures from `src-tauri/tests/fixtures/audio/`; never the owner's real `~/Downloads/Telegram Desktop` (P2). The manual check in Task 1 only observes the real folder, read-only.
- Tests run one file at a time: `cargo test --test <name> -- --test-threads=1`, `pnpm vitest run <file> --no-file-parallelism` (P10).

## Review Focus

1. **Partial downloads:** a file that is still growing must never be listed or played (Task 2, AC-004-1).
2. **Double events:** create + several modify + close events for one file produce exactly one track and one announcement (Task 2, Task 4, AC-004-2).
3. **Playback isolation:** watcher work runs off the player thread and never touches `PlayQueue` (Task 5, AC-004-5).
4. **Watcher failure:** inotify limit or folder removal shows "Not watching" and falls back to polling instead of silently stopping (Task 3).
5. **Rename inside the folder:** keeps the same track through the fingerprint (spec 002), not a remove + add.

---

### Task 1: Observe Telegram Desktop's download naming (planning check)

**Files:**
- Create: `specs/004-folder-watcher/notes/telegram-download-naming.md`

**Interfaces:**
- Produces: the list of temporary names or extensions to ignore (if any), recorded in the note and used by Task 2 as `IGNORED_TEMP_PATTERNS` in `constants/formats.rs`.

- [ ] **Step 1:** Install the observer tool if missing: `[owner]` runs `sudo apt install inotify-tools`.
- [ ] **Step 2:** Run, read-only: `inotifywait -m -e create,modify,moved_to,moved_from,close_write,delete "$HOME/Downloads/Telegram Desktop" | tee /tmp/claude-…/scratchpad/tg-events.log` while the owner downloads one song in Telegram Desktop. Stop after the download completes.
- [ ] **Step 3:** Record in the note: whether Telegram writes the final name from the start or uses a temporary name and renames (`moved_to`), the event sequence, and how long between the last `modify` and `close_write`.
- [ ] **Step 4:** Update FR-004-3 in `spec.md` only if the result differs from the spec's assumption (a spec change, so it goes in its own commit and is shown to the owner).
- [ ] **Step 5:** Commit `docs(watcher): record telegram desktop download naming`.

### Task 2: DownloadSettler

**Files:**
- Create: `src-tauri/src/watcher/download_settler.rs`, `src-tauri/src/watcher/mod.rs`, `src-tauri/src/types/settle.rs` (`SettleOutcome { Settled(PathBuf), Pending, GaveUp(PathBuf), Ignored }`), `src-tauri/tests/download_settler.rs`
- Modify: `src-tauri/src/constants/timing.rs`, `src-tauri/src/constants/formats.rs`

**Interfaces:**
- Consumes: `Clock` trait (from `app/`, spec 000, or added here in `types/clock.rs` if absent), `TrackDecoder::probe(&Path) -> Result<(), AppError>` (spec 005; until 005 lands, a `DecodeProbe` trait with a symphonia-backed impl in `player/`).
- Produces: `DownloadSettler::observe(&mut self, path)`, `DownloadSettler::poll(&mut self, now) -> Vec<SettleOutcome>`, `DownloadSettler::forget(path)`.

- [ ] **Step 1:** Write `tests/download_settler.rs`: growing file is `Pending` until size is stable 3 s (fake clock); stable but undecodable stays pending; decodable stable file is `Settled` once only; file growing past 10 min yields `GaveUp`; hidden, `.txt`, sub-100 KB and Task 1 temp names are `Ignored`; a `.ogg` Opus fixture is `Ignored` after probe (FR-002-3).
- [ ] **Step 2:** Run `cargo test --test download_settler -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement the settle state machine (`HashMap<PathBuf, Candidate { last_size, stable_since, first_seen }>`).
- [ ] **Step 4:** Run the same command: PASS.
- [ ] **Step 5:** Commit `feat(watcher): settle downloads before listing them`.

### Task 3: FolderWatcher with health and polling fallback

**Files:**
- Create: `src-tauri/src/watcher/folder_watcher.rs`, `src-tauri/src/watcher/watch_health.rs`, `src-tauri/tests/folder_watcher.rs`
- Modify: `src-tauri/src/app/app_builder.rs` (start the watcher after the start-up scan), `src-tauri/src/library/library_scanner.rs` (expose `scan_one(&Path) -> Option<Track>` and `mark_missing_path(&Path)` if spec 002 did not already)

**Interfaces:**
- Consumes: `LibraryScanner`, `EventEmitter`, `SettingsStore` (watched folder), `AppPaths`.
- Produces: `FolderWatcher::start(folder) -> Result<(), AppError>`, `FolderWatcher::stop()`, `FolderWatcher::status() -> FolderStatus` (fields `watching`, `watch_error`), emits `folder:status`; on inotify `MaxFilesWatch` error the `watch_error` text includes `fs.inotify.max_user_watches` and polling every 60 s starts (FR-004-8, FR-004-9).

- [ ] **Step 1:** Write `tests/folder_watcher.rs` with a temp folder: copying a fixture in chunks produces exactly one `scan_one` call after settling (AC-004-1 logic); deleting it calls `mark_missing_path` within 5 s (AC-004-3); renaming inside the folder produces no new track (fingerprint, FR-004-4); removing the folder sets `watching = false` with an error, recreating it and calling `retry` resumes; a simulated watch error switches to polling.
- [ ] **Step 2:** Run `cargo test --test folder_watcher -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement: debouncer thread → channel → settler tick every 500 ms → scanner. Restart the watcher when `settings.watched_folder` changes.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(watcher): watch the folder and fall back to polling`.

### Task 4: NewTrackAnnouncer and the "New" rule

**Files:**
- Create: `src-tauri/src/watcher/new_track_announcer.rs`, `src-tauri/tests/new_track_announcer.rs`
- Modify: `src-tauri/src/library/track_mapper.rs` (`is_new` per FR-004-5), `src-tauri/tests/track_mapper.rs` (add `is_new` cases)

**Interfaces:**
- Consumes: `EventEmitter`, `Notifier` (spec 009; a `NewTrackNotifier` trait so this task does not wait for 009), `SettingsStore` (`notify_new_downloads`), `WindowLifecycle::is_focused()` (spec 009, same trait approach).
- Produces: `NewTrackAnnouncer::push(TrackId)`, `NewTrackAnnouncer::tick(now)`; emits `library:new-tracks` with all IDs collected in a 10 s window (FR-004-6); calls the notifier only when the window is not focused and the setting is on (FR-004-7).

- [ ] **Step 1:** Tests: 3 pushes within 10 s → one event with 3 IDs (AC-004-4 logic); pushes 11 s apart → two events; notifier called only when unfocused and enabled. `track_mapper` cases: new when `first_seen_at` is after the previous session's last scan; not new after a completed play (AC-004-6) or after 7 days.
- [ ] **Step 2:** Run `cargo test --test new_track_announcer -- --test-threads=1`, then `cargo test --test track_mapper -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run both, one after the other: PASS.
- [ ] **Step 5:** Commit `feat(watcher): group and announce new downloads`.

### Task 5: UI messages, folder box status and playback isolation check

**Files:**
- Create: `src/services/__tests__/newTracksMessage.test.ts`, `src/utils/newTracksMessage.ts`
- Modify: `src/state/useLibraryStore.ts` (handle `library:new-tracks`, `folder:status`), `src/layout/Sidebar.tsx` (folder box: green pulse + "Watching folder", or "Not watching" + reason + Retry), `src/constants/labels.ts`

**Interfaces:**
- Consumes: events `library:new-tracks`, `folder:status`, `library:changed`; command `get_folder_status`; a `retry_watch` handled by calling `choose_folder` with the current path (no new command).
- Produces: `NewTracksMessage.build(tracks: Track[]): string` giving exactly the texts of FR-004-6 ("New from Telegram: <title> — <artist>", "… · needs a name", "3 new tracks from Telegram").

- [ ] **Step 1:** Write `newTracksMessage.test.ts` for the three message forms.
- [ ] **Step 2:** Run `pnpm vitest run src/services/__tests__/newTracksMessage.test.ts --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement the helper, the store handlers, the toast and the folder box states.
- [ ] **Step 4:** Run: PASS. Manual checks in the dev app with a test folder chosen in settings (never the real folder): AC-004-1 with `pv -L 500k fixture.mp3 > folder/x.mp3`, AC-004-3, AC-004-4 (copy 3 files at once), AC-004-5 (play music during all of it, listen for gaps, check the queue panel is unchanged), AC-004-6.
- [ ] **Step 5:** Commit `feat(ui): announce new downloads and show watcher status`.

### Task 6: Real Telegram download check (owner)

- [ ] **Step 1:** With Dropify pointed at `~/Downloads/Telegram Desktop`, the owner downloads one song in Telegram Desktop. Expected: listed once after the download ends, "New" badge, one toast (AC-004-2).
- [ ] **Step 2:** Record the result in `tasks.md`.

## Coverage

| Requirement | Task |
|---|---|
| FR-004-1 | 3 |
| FR-004-2 | 2 |
| FR-004-3 | 1, 2 |
| FR-004-4 | 3 |
| FR-004-5 | 4 |
| FR-004-6 | 4, 5 |
| FR-004-7 | 4 |
| FR-004-8, FR-004-9 | 3, 5 |
| FR-004-10 | 3, 5 |
| AC-004-1 | 2, 3, 5 |
| AC-004-2 | 6 |
| AC-004-3 | 3, 5 |
| AC-004-4 | 4, 5 |
| AC-004-5 | 5 |
| AC-004-6 | 4, 5 |
