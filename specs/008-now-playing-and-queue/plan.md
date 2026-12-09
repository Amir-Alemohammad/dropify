# Spec 008 Now Playing Bar and Queue: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The player bar along the bottom (now playing, transport, seek, volume, queue button) and the queue drawer (now playing, up next, then from the context), both pure views of the core's player state, with the keyboard shortcuts and window title of spec 008.

**Architecture:** No new core logic beyond spec 005: the UI renders `usePlayerStore` (fed by `player:state`, `player:position`, `player:queue`) and calls the TS `PlayerService`. The only core additions are the queue editing commands already listed in interfaces.md (`remove_up_next`, `move_up_next`, `clear_up_next`, `jump_to`) if spec 005 has not yet exposed them as commands, and a window title update done by the core on `player:state` (so it also works while the WebView is destroyed, spec 009). Components: `PlayerBar` (three parts), `SeekBar`, `VolumeSlider`, `QueueDrawer`. Shortcuts live in `constants/shortcuts.ts` and one `ShortcutController` class.

**Tech Stack:** React + TypeScript, Zustand, CSS from `styles/tokens.css`, Tauri 2 window API (title, in the core), Vitest.

**Spec:** `specs/008-now-playing-and-queue/spec.md` (constitution P5, P6, P8, P9, P10; ADR-0003, ADR-0004). Visual reference: `docs/design/prototype.html`. Contract: `docs/design/interfaces.md`.

## Global Constraints

- The UI never computes play order; it shows `QueueSnapshot` as delivered (P5).
- The seek bar never jumps back while dragging; it seeks once on release (FR-008-3).
- Title and artist use `dir="auto"`, ellipsis, full text in `title` tooltip (P6).
- Durations use the mono font with tabular figures (spec 001).
- Shortcuts are ignored while focus is in a text field.
- Tests one file at a time (P10).

### Carried from spec 001

- The overlay queue drawer at 1100 px and below needs Escape-to-close and focus handling.

## Review Focus

1. **Seek drag versus position events:** no flicker or jump-back while 4 position events per second arrive during a drag (Task 2).
2. **Queue drawer with long contexts:** 2,000-track context renders 50 upcoming plus "and N more" without lag (Task 4).
3. **Narrow widths:** drawer overlays at 1100 px and below; the bar has two rows at 760 px and below (Task 1, Task 4).
4. **Window title with the WebView destroyed:** title still follows the track (Task 5).

---

### Task 1: PlayerBar layout and now-playing part

**Files:**
- Create: `src/layout/PlayerBar.tsx`, `src/layout/NowPlaying.tsx`, `src/layout/TransportControls.tsx`, `src/styles/player-bar.css`, `src/layout/__tests__/PlayerBar.test.tsx`
- Modify: `src/layout/AppShell.tsx`

**Interfaces:**
- Produces: left part (cover, title, artist, like heart; title opens the source view and scrolls to the row, artist opens the artist), middle (shuffle, previous, round play/pause, next, repeat showing "1" for One), right (queue button, volume icon, slider). Empty state "Nothing playing · Pick a track to start"; Play there calls `play_context` with All tracks from the top (FR-008-2).
- Consumes: `usePlayerStore`, `useLibraryStore` (track lookup), `PlayerService`, `PlaylistService.toggle_like`, `useUiStore` (navigate).

- [ ] **Step 1:** Vitest: with an empty store the bar shows the empty text; with a current track it shows title and artist with `dir="auto"`; clicking Play with nothing loaded calls `play_context` with kind All; repeat One shows the "1" marker; shuffle on adds the accent class.
- [ ] **Step 2:** Run `pnpm vitest run src/layout/__tests__/PlayerBar.test.tsx --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(player-ui): player bar with now playing and transport controls`.

### Task 2: SeekBar

**Files:**
- Create: `src/components/SeekBar.tsx`, `src/components/SeekController.ts` (class: drag state, target time, release), `src/components/__tests__/SeekController.test.ts`

**Interfaces:**
- Produces: `SeekController` with `beginDrag()`, `dragTo(fraction)`, `release(): number | null` (ms to seek), `display(positionMs)`; arrows on the focused bar seek by 5 s (FR-008-4).
- Consumes: `PlayerService.seek`, `player:position` via store.

- [ ] **Step 1:** Test: during a drag, `display()` returns the drag target, not incoming positions; `release()` returns the target once and then `null`; a click (begin + release without move) seeks to the click point; ArrowRight adds 5,000 ms clamped to the duration.
- [ ] **Step 2:** Run `pnpm vitest run src/components/__tests__/SeekController.test.ts --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement controller and component.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(player-ui): seek bar with drag-then-seek`.

### Task 3: VolumeSlider and keyboard shortcuts

**Files:**
- Create: `src/components/VolumeSlider.tsx`, `src/constants/shortcuts.ts`, `src/services/ShortcutController.ts`, `src/services/__tests__/ShortcutController.test.ts`

**Interfaces:**
- Produces: wheel over the slider changes volume by 5; volume icon toggles mute. `ShortcutController.handle(event, focusInTextField)`: Ctrl+Right/Left next/previous, Ctrl+Up/Down volume ±5, Space toggle play (spec 006 shares this controller).
- Consumes: `PlayerService.set_volume`, `toggle_mute`, `next`, `previous`, `toggle_play`.

- [ ] **Step 1:** Test: each shortcut calls the right service method; nothing fires when `focusInTextField` is true; volume clamps to 0-100.
- [ ] **Step 2:** Run `pnpm vitest run src/services/__tests__/ShortcutController.test.ts --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(player-ui): volume slider and player shortcuts`.

### Task 4: QueueDrawer

**Files:**
- Create: `src/layout/QueueDrawer.tsx`, `src/layout/QueueSection.tsx`, `src/styles/queue-drawer.css`, `src/layout/__tests__/QueueDrawer.test.tsx`
- Modify: `src/state/useUiStore.ts` (drawer open state, remembered with try/catch storage), `src/layout/AppShell.tsx`

**Interfaces:**
- Produces: sections "Now playing", "Next up · added by you", "Then, from <context label>" with "(shuffled)"; first 50 of `then`, then "and N more" from `then_total`; click jumps (`jump_to`); up next items have × (`remove_up_next`) and drag reorder (`move_up_next`); "Clear" (`clear_up_next`). Beside the list above 1100 px, overlay at and below.
- Consumes: `usePlayerStore` (`QueueSnapshot`, `PlayerState.context_label`, `shuffle`), `PlayerService`, `useRowReorder` (spec 007).

- [ ] **Step 1:** Vitest: renders the three sections from a snapshot; shows "and 1950 more" for `then_total` 2000; × calls `remove_up_next(index)`; Clear calls `clear_up_next`; clicking a "Then" item calls `jump_to` with its queue index.
- [ ] **Step 2:** Run `pnpm vitest run src/layout/__tests__/QueueDrawer.test.tsx --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement; add the four queue commands in `src-tauri/src/commands/player.rs` if spec 005 has not.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(player-ui): queue drawer`.

### Task 5: Window title and end-to-end check

**Files:**
- Create: `src-tauri/src/desktop/window_title.rs` (`WindowTitle` class), `src-tauri/tests/window_title.rs`
- Modify: `src-tauri/src/app/` (subscribe `WindowTitle` to player state changes)

**Interfaces:**
- Produces: `WindowTitle::format(track: Option<&Track>, playing: bool) -> String`: "<title> — <artist> · Dropify" while playing, "Dropify" otherwise; applied to the main window when it exists.
- Consumes: `PlayerService` state change hook, `TrackRepository`.

- [ ] **Step 1:** Test `format`: playing with title and artist; playing with unknown artist uses the raw file name rule from `Track`; paused or nothing gives "Dropify".
- [ ] **Step 2:** Run `cargo test --test window_title -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement and wire.
- [ ] **Step 4:** Run: PASS. Manual in `pnpm tauri dev` with fixtures: AC-008-1 to AC-008-6.
- [ ] **Step 5:** Commit `feat(player-ui): window title follows the playing track`; update `tasks.md` and the README status row.

## Carry-forward from spec 005

Ruling R68 moved these manual checks here, because spec 005 has no UI to drive playback and an agent-driven run would play sound on the owner's speakers. Spec 005 recorded only the decode check (AC-005-7) in its `tasks.md` Notes.

- [x] AC-005-1 to AC-005-5: play, pause, seek, next, previous and queue behaviour, through the player bar UI.
- [ ] AC-005-9 (moved to 009, R77): close the window while playing; PSS stays under 80 MB, measured from `/proc/<pid>/smaps_rollup` summed over the app's process tree.
- [x] AC-005-10: quit at about 1:23, restart; same track, same position, same queue, paused.
- [x] AC-005-11: owner unplugs headphones during playback (R58); playback pauses, and Play resumes on the new device. If unplug does not pause under PipeWire, add a follow-up for a default-sink listener (R63).
- [ ] AC-002-7 (moved to 006): no audio gap while a library scan runs.
- [x] Owner's audible check: real playback of the `.m4a` files and a few MP3s sounds clean (no clicks, no long gaps between tracks).
