# Spec 009 Ubuntu Desktop Integration: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dropify behaves like a real Ubuntu app: MPRIS for media keys, the GNOME sound menu and lock screen; music keeps playing with the window closed while the WebView is destroyed to save memory; one instance only; a tray icon; new-download notifications; suspend inhibited while playing; a settings screen; Ctrl+Q quits cleanly.

**Architecture:** All in the core's `desktop/` module, each class with one job: `MprisBridge` (mpris-server `LocalServer` on the Tauri async runtime, maps MPRIS calls to `PlayerService` and player state changes to MPRIS properties), `TrayMenu` (Tauri 2 `tray-icon` feature, AppIndicator on Ubuntu), `Notifier` (tauri-plugin-notification), `SuspendInhibitor` (zbus call to `org.freedesktop.login1.Manager.Inhibit("idle:sleep", ...)`, holding the returned fd while playing), `WindowLifecycle` (close-request handling, destroy and recreate the main `WebviewWindow`, show on dock click, second instance, MPRIS Raise). `SettingsStore` (spec 000) gains the fields of `Settings` from interfaces.md; `update_settings` applies them live (tray on or off, inhibit on or off). The UI adds `SettingsView` and a gear button. Player state survives the window because it lives in `PlayerService` (P5).

**Tech Stack:** Tauri 2 (`tray-icon` feature), `tauri-plugin-single-instance`, `tauri-plugin-notification`, `mpris-server`, `zbus`, React + TypeScript, Vitest. Manual checks with `playerctl` (installed in spec 000).

**Spec:** `specs/009-desktop-integration/spec.md` (constitution P3, P4, P5, P9, P10, P11; ADR-0002, ADR-0004). Contract: `docs/design/interfaces.md`.

## Global Constraints

- MPRIS bus name `org.mpris.MediaPlayer2.dropify`, identity "Dropify", desktop entry `dropify` (FR-009-1).
- Media keys only through MPRIS; no global key grabs (FR-009-2).
- Close while playing and `keep_playing_when_closed` true: hide by destroying the WebView window; otherwise quit (FR-009-3, FR-009-4).
- Defaults from interfaces.md `Settings`: keep playing true, notify new downloads true, notify now playing false, tray true, inhibit suspend true.
- Notifications are local D-Bus only; no network (P3).
- Start at login is not built (FR-009-11; later idea 113).
- Hidden-window memory target under 80 MB PSS (P4), measured as in spec 010.
- Tests one file at a time (P10).

## Carry-forward from spec 005 and 008

- AC-005-9 (ruling R77): today closing the window quits the app. Task 4 (WindowLifecycle) must keep playback running with the window closed; then measure PSS with the window closed while playing (target under 80 MB, P4), summing `/proc/<pid>/smaps_rollup` over the app's process tree, and record it in spec 005's tasks.md Notes.
- The window title is set by the core (`TitleObserver`, src-tauri/src/desktop/), so it keeps following the track while the WebView is destroyed; recheck it when the window is re-created.
- Owner reminder (2026-12-09): the tray icon must show in the Ubuntu top bar (FR-009-7, AC-009-6). This machine has the `ubuntu-appindicators@ubuntu.com` extension enabled and `libayatana-appindicator3-1` installed; verify the icon in the owner check session, with its Play/Pause, Next, Show and Quit items.
- Headphone unplug pausing playback was confirmed by the owner on 2026-12-09 (AC-005-11), so the R63 PipeWire default-sink listener is not needed.

## Carry from spec 004

- Spec 009 implements the `NewTrackNotifier` trait and wires it in `AppState` in place of `NoopNewTrackNotifier`. Do not add a second `library:new-tracks` listener: the announcer (`new_track_announcer.rs`) already checks the `notify_new_downloads` setting and the window focus before it calls the notifier. This replaces the Task 5 plan that has `Notifier` listen to the event and check focus itself.
- Focus comes from `WindowLifecycle` through the `WindowFocus` trait (today `TauriWindowFocus`).
- A missing or destroyed window counts as not focused (done in 004: `TauriWindowFocus` returns false then), because the WebView is destroyed on close and FR-004-7 exists for that case. Only a failure to read an existing window's state stays "focused".

## Review Focus

1. **Destroy and recreate:** after five hide and show cycles, the view, scroll position and player state are restored and memory does not grow (Task 4).
2. **MPRIS while hidden:** `playerctl` works with no WebView alive (Task 2, Task 4).
3. **Inhibitor lifetime:** the inhibit fd is released on pause, on quit and on crash paths (Drop) (Task 5).
4. **Tray on GNOME:** the icon appears with the built-in AppIndicator extension and disappears when the setting is turned off without a restart (Task 3).
5. **Single instance:** a second launch focuses or recreates the window, never starts a second player (Task 4).

---

### Task 1: Settings fields and settings screen

**Files:**
- Create: `src/views/SettingsView.tsx`, `src/views/__tests__/SettingsView.test.tsx`, `src/services/SettingsService.ts` (if not created by spec 000), `src-tauri/tests/settings_store.rs` (extend if exists)
- Modify: `src-tauri/src/types/settings.rs`, `src-tauri/src/settings/settings_store.rs` (defaults, migration of older files missing fields), `src-tauri/src/commands/settings.rs`, `src/layout/Sidebar.tsx` (gear button), `src/constants/shortcuts.ts` (Ctrl+,)

**Interfaces:**
- Produces: `Settings` with all interfaces.md fields; `update_settings` saves, emits `settings:changed` and notifies listeners (`SettingsStore::subscribe`). Settings screen: watched folder (Choose folder…, spec 002), theme (spec 001), keep playing when closed, notifications for new downloads, now-playing notifications, tray icon, suspend inhibit, About (version from `app_version`, data locations, licenses list from spec 010).
- Consumes: `SettingsStore`, `AppPaths`, `EventEmitter`.

- [ ] **Step 1:** Tests: Rust, a settings file without the new fields loads with the defaults; a saved change round-trips. Vitest, toggling "Tray icon" calls `update_settings` with `show_tray_icon` false.
- [ ] **Step 2:** Run `cargo test --test settings_store -- --test-threads=1` then `pnpm vitest run src/views/__tests__/SettingsView.test.tsx --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run both: PASS.
- [ ] **Step 5:** Commit `feat(desktop): settings fields and settings screen`.

### Task 2: MprisBridge

**Files:**
- Create: `src-tauri/src/desktop/mod.rs`, `src-tauri/src/desktop/mpris_bridge.rs`, `src-tauri/src/desktop/mpris_metadata.rs` (`MprisMetadataMapper`), `src-tauri/tests/mpris_metadata.rs`
- Modify: `src-tauri/src/app/` (start the bridge), `src-tauri/Cargo.toml` (`mpris-server`)

**Interfaces:**
- Produces: MPRIS root (Identity, DesktopEntry, CanRaise, CanQuit, Raise calls `WindowLifecycle::show`, Quit calls `quit_app` path) and player (PlayPause, Play, Pause, Next, Previous, Seek, SetPosition, Volume 0.0-1.0, Shuffle, LoopStatus None/Playlist/Track, Metadata `mpris:trackid`, `xesam:title`, `xesam:artist`, `xesam:album`, `mpris:length` µs, `mpris:artUrl` `file://` cover, PlaybackStatus, Position). Emits Seeked on seek.
- Consumes: `PlayerService` (commands and state subscription), `TrackRepository`.

- [ ] **Step 1:** Test `MprisMetadataMapper`: a `Track` with cover maps to the expected keys, length in microseconds, `file://` art URL percent-encoded for a Persian path; `RepeatMode` maps to LoopStatus and back; volume 70 maps to 0.7.
- [ ] **Step 2:** Run `cargo test --test mpris_metadata -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement mapper and bridge.
- [ ] **Step 4:** Run: PASS. Manual: `playerctl -p dropify metadata`, `playerctl -p dropify play-pause`, keyboard media keys with another app focused, GNOME sound menu and lock screen (AC-009-1 to AC-009-3).
- [ ] **Step 5:** Commit `feat(desktop): MPRIS bridge for media keys and the sound menu`.

### Task 3: TrayMenu

**Files:**
- Create: `src-tauri/src/desktop/tray_menu.rs`, `src-tauri/icons/tray/` (symbolic 22 px light and dark from the spec 001 mark)
- Modify: `src-tauri/Cargo.toml` (`tauri` feature `tray-icon`), `src-tauri/src/app/`

**Interfaces:**
- Produces: `TrayMenu::install(app)`, `TrayMenu::remove()`, items Play/Pause (label follows state), Next, Show, Quit; click toggles window visibility. Reacts to `show_tray_icon` changes live (FR-009-7).
- Consumes: `PlayerService`, `WindowLifecycle`, `SettingsStore::subscribe`.

- [ ] **Step 1:** Test (in `src-tauri/tests/tray_menu.rs`): `TrayMenu::labels(playing)` returns "Pause" when playing and "Play" when paused (pure method; the AppIndicator part is checked manually).
- [ ] **Step 2:** Run `cargo test --test tray_menu -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run: PASS. Manual AC-009-6.
- [ ] **Step 5:** Commit `feat(desktop): tray icon with playback menu`.

### Task 4: WindowLifecycle and single instance

**Files:**
- Create: `src-tauri/src/desktop/window_lifecycle.rs`, `src-tauri/src/desktop/close_policy.rs` (`ClosePolicy`), `src-tauri/tests/close_policy.rs`, `src/state/restoreUiPrefs.ts` (on WebView recreate, restores view and scroll from `Settings.ui`, spec 006 Task 6)
- Modify: `src-tauri/Cargo.toml` (`tauri-plugin-single-instance`), `src-tauri/src/app/`, `src-tauri/src/commands/app.rs` (`quit_app`), `src/App.tsx` (Ctrl+Q)

**Interfaces:**
- Produces: `ClosePolicy::decide(playing, keep_playing_when_closed) -> CloseAction { Hide, Quit }`. `WindowLifecycle`: on close-request with Hide, saves nothing extra (last view, sort and scroll are already in `Settings.ui`, written by spec 006) and destroys the WebView window; `show()` recreates `main` with the same config and focuses it; dock activation, second instance (plugin callback) and MPRIS Raise all call `show()`. `quit_app` saves player state (spec 005 `PlayerStateStore`) and exits. No extra commands: the UI restores from `get_settings().ui` (`UiPrefs`, spec 006).
- Consumes: `PlayerService`, `SettingsStore`, `PlayerStateStore`.

- [ ] **Step 1:** Test `ClosePolicy`: playing and keep true gives Hide; playing and keep false gives Quit; paused gives Quit.
- [ ] **Step 2:** Run `cargo test --test close_policy -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement lifecycle, plugin, `quit_app` and the restore from `Settings.ui`.
- [ ] **Step 4:** Run: PASS. Manual: AC-009-4 (close while playing, music continues, dock reopens same view; measure RSS as in `docs/release-checklist.md`), AC-009-5 (second `dropify` focuses the first, `pgrep -c dropify` is 1), Ctrl+Q saves state (FR-009-9).
- [ ] **Step 5:** Commit `feat(desktop): close to background, recreate window, single instance`.

### Task 5: Notifier and SuspendInhibitor

**Files:**
- Create: `src-tauri/src/desktop/notifier.rs`, `src-tauri/src/desktop/notification_text.rs` (`NotificationText`), `src-tauri/src/desktop/suspend_inhibitor.rs`, `src-tauri/tests/notification_text.rs`, `src-tauri/tests/suspend_inhibitor.rs`
- Modify: `src-tauri/Cargo.toml` (`tauri-plugin-notification`, `zbus`), `src-tauri/src/app/`

**Interfaces:**
- Produces: `Notifier` listens to `library:new-tracks` and, when `notify_new_downloads` is on and the window is hidden or unfocused, shows "New from Telegram" with `NotificationText::new_tracks(&[Track])` ("<title> — <artist>", "<file> · needs a name", or "3 new tracks from Telegram"); on track change shows now playing only if `notify_now_playing` (FR-009-8, FR-004-7). `SuspendInhibitor` with `acquire()` / `release()` driven by `PlayerState.playing` and `inhibit_suspend`, behind a `LoginManager` trait so tests use a fake.
- Consumes: `EventEmitter` subscriptions, `SettingsStore`, `PlayerService` state hook, `WindowLifecycle::is_visible_and_focused`.

- [ ] **Step 1:** Tests: `NotificationText` for one tagged, one needs-tags, and three tracks; `SuspendInhibitor` with a fake manager acquires once on play, releases on pause, does nothing when the setting is off, and releases on drop.
- [ ] **Step 2:** Run `cargo test --test notification_text -- --test-threads=1`, then `cargo test --test suspend_inhibitor -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run both: PASS. Manual: copy a fixture into the test watched folder with the window hidden, a notification appears; `systemd-inhibit --list` shows Dropify while playing and not while paused (AC-009-7).
- [ ] **Step 5:** Commit `feat(desktop): new-download notifications and suspend inhibit`; update `tasks.md` and the README status row.
