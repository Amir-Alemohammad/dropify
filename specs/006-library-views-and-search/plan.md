# Spec 006 Library Views and Search: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The main window's views (All tracks, Recently added, Artists, one artist, Liked, Needs tags, playlists), the track list with its columns, badges, row actions and context menu, sorting, and instant search that treats Persian and Arabic letter variants as equal, all in an English interface that renders Persian names correctly.

**Architecture:** The core sends the full present-track list once (`list_tracks`) and then deltas (`library:changed`). The UI keeps them in `useLibraryStore` and does view filtering, sorting and search in memory, which is fast enough for thousands of tracks and avoids a round trip per keystroke. The same normalization rules exist on both sides: `search::TextNormalizer` in Rust (used for artist grouping and `KnownArtists`) and `TextNormalizer` in TypeScript (used for search and sort), both tested against one shared table of cases (`docs/design/normalization-cases.json`, read by both test files). One `TracksView` component renders every track view from a `ViewSpec` (filter, default sort, header label, empty state). `ArtistsView` renders the artist grid. `TrackList` switches to a virtualised list above 2,000 rows (FR-006-16). The last view, the sort per view and the scroll position are kept in `useUiStore` and saved by the core in the settings file (a `ui` table written through `SettingsStore`), not in browser storage, so they survive the WebView being destroyed while the window is hidden (spec 009). See Task 6.

**Tech Stack:** React 18, TypeScript, Zustand, `@tanstack/react-virtual` (virtualised list), Vitest. Rust: `unicode-normalization` for diacritic stripping in `TextNormalizer`.

**Spec:** `specs/006-library-views-and-search/spec.md` (constitution P5, P6, P7, P8, P9, P10; ADR-0003). Contract: `docs/design/interfaces.md`. Visual reference: `docs/design/prototype.html`.

## Global Constraints

- English interface text (FR-006-18), all strings in `src/constants/labels.ts`. Every title, artist, file name and playlist name element has `dir="auto"` (P6).
- `TextNormalizer` rules (FR-006-10), applied in this order: Unicode NFKD and drop combining marks (diacritics, including Arabic harakat); drop tatweel `ـ`; map Arabic `ي`→`ی`, `ك`→`ک` and `ى`→`ی`; map Arabic-Indic `٠-٩` and Persian `۰-۹` digits to `0-9`; replace ZWNJ `U+200C`, `_` and `-` with a space; lower-case; collapse whitespace; trim.
- Constants: `VIRTUALIZE_ABOVE = 2000` (`src/constants/views.ts`), `RECENT_DAYS = 30`, `SEARCH_BUDGET_MS = 50`.
- Sort options (`src/constants/sort.ts`): `added` (default), `title`, `artist`, `duration`, `playCount`. Tracks with no artist sort last under `artist`. Comparison uses `Intl.Collator(undefined, { sensitivity: "base", numeric: true })` on normalized text.
- Components are small and single-purpose (P9); the view logic lives in plain classes (`ViewFilter`, `TrackSorter`, `TrackSearch`, `ArtistGrouper`) in `src/services/library/`, each with its own test file.
- Tests run one file at a time: `pnpm vitest run <file> --no-file-parallelism`, `cargo test --test <name> -- --test-threads=1` (P10).
- WebKitGTK is the target engine (ADR-0002): no Chromium-only CSS; check in `pnpm tauri dev`, not only in a browser.

### Carried from spec 001

- Hide the date column at 1100 px and below; at 760 px and below rows show cover, title, artist and a "⋯" button (FR-001-8, AC-001-5).
- Nav items get `aria-current="page"` with real routing (update the CSS selector to match).
- Use `IconButton` (`src/components/IconButton.tsx`) for icon-only buttons.

### Carry-forward from spec 003

- Run spec 003 Task 8 Steps 1-4 (the AC-003-4 to AC-003-8 in-app checks) once the track list can open `TagEditorDialog`. They were deferred by ruling R51 because no list existed to open the dialog.
- Owner decision (2026-12-04, replaces R50): with "Also save into the file", write the title and artist exactly as the dialog shows them, guessed values included, while still creating overrides only for fields the user changed (R49). This needs a small change: the dialog or `TrackEditor` must pass the displayed values to `TrackFileWriter` when `write_to_file` is set. Add a test.
- Owner decision (2026-12-04): in narrow windows (760 px or less) the sidebar folder box is hidden, so put a Rescan action somewhere reachable there (for example the top bar or a menu), with the same "No new files" / "N new files" toast.
- `update_settings` rejects a changed `watched_folder` with `InvalidInput`; `choose_folder` is the only way to switch folders. Any settings save (for example from a UI prefs service) must merge onto the latest settings and send the current folder unchanged.
- During the in-app write checks, count how many real files the tag writer refuses because lofty's strict read fails (for example zero-length ID3v2 frames). If refusals are common, plan a fix.
- Known minor: an MP3 whose ID3v2 tag sits after junk bytes gets a second tag at the front holding only title and artist, which hides the old tag's other fields (they are not erased).

### Carry-forward from spec 008

- Title and artist in the player bar are plain text (ruling R70): wire them to open the source view (scrolled to the row) and the artist view once real navigation exists.
- "Play next" and "Add to queue" from a track row's menu (AC-008-4 and AC-005-2 through the real UI; spec 008 checked them through a dev-console `invoke`).
- `ShortcutController` (src/services/ShortcutController.ts, key map in src/constants/shortcuts.ts) is shared: add the library shortcuts there instead of a second listener.
- In the owner check session, also confirm one mouse-wheel notch over the volume slider moves the volume by 5; if not, lower `WHEEL_NOTCH_PX` (src/constants) to 40. Glance at the taller seek-bar hit area and the queue button's accent while the drawer is open.
- AC-002-7: check there is no audio gap while a library scan runs (press Rescan during playback) in the owner check session.
- When `TagEditorDialog` is mounted, Escape must not also close the overlay queue drawer (`useOverlayDrawer` listens on `document`; the dialog's Escape handler does not stop propagation), and the global player shortcuts (`useShortcuts`) must pause while a modal is open, for example by skipping events from inside `[aria-modal="true"]`.
- The window title must refresh when the playing track's tags change: `title_updater.rs` updates only on `player:state`, so also refresh on `library:changed` for the current track id.

## Review Focus

1. **Normalization parity:** Rust and TypeScript `TextNormalizer` give identical output for every shared case (Task 1).
2. **Search speed with 2,000 tracks** under 50 ms per keystroke, measured, not assumed (Task 3, AC-006-7).
3. **Context freezing:** clicking a row passes the current filtered and sorted IDs as the `PlayContext`; later sort changes do not alter playback (Task 4, spec 005 FR-005-3).
4. **Persian layout:** mixed Persian and English rows align correctly in WebKitGTK (Task 4 screenshot).
5. **Keyboard access:** every action reachable without a mouse (Task 5, FR-006-15).

---

### Task 1: TextNormalizer in Rust and TypeScript

The Rust `TextNormalizer` and its test file `src-tauri/tests/text_normalizer.rs` already exist from spec 003 Task 1. This task moves its cases into the shared JSON, fills any rule of FR-006-10 it lacks (for example `ى` and NFKD diacritic stripping), and adds the TypeScript twin.

**Files:**
- Create: `docs/design/normalization-cases.json` (input → expected pairs: Arabic `ي`/`ك`, ZWNJ, `_`, `-`, Persian and Arabic-Indic digits, harakat, tatweel, mixed case, repeated spaces), `src/services/library/TextNormalizer.ts`, `src/services/library/__tests__/TextNormalizer.test.ts`
- Modify: `src-tauri/src/search/text_normalizer.rs`, `src-tauri/tests/text_normalizer.rs` (both from spec 003)

**Interfaces:**
- Produces: Rust `TextNormalizer::normalize(&str) -> String`; TS `TextNormalizer.normalize(s: string): string`. Both read the same JSON in tests.

- [ ] **Step 1:** Change the Rust test file to read `normalization-cases.json` and write the TypeScript test against the same file.
- [ ] **Step 2:** Run `cargo test --test text_normalizer -- --test-threads=1`, then `pnpm vitest run src/services/library/__tests__/TextNormalizer.test.ts --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Extend the Rust normalizer and implement the TypeScript one.
- [ ] **Step 4:** Run both, one after the other: PASS.
- [ ] **Step 5:** Commit `feat(search): shared text normalizer for persian and english`.

### Task 2: Library store and view model classes

**Files:**
- Create: `src/state/useLibraryStore.ts` (if spec 002's UI task did not create it; otherwise modify), `src/types/view.ts` (`ViewSpec`, `ViewId`), `src/constants/views.ts`, `src/constants/sort.ts`, `src/services/library/ViewFilter.ts`, `src/services/library/TrackSorter.ts`, `src/services/library/ArtistGrouper.ts`, matching `__tests__/*.test.ts`
- Modify: `src-tauri/src/library/library_service.rs` (artist grouping key uses `TextNormalizer`, FR-006-12)

**Interfaces:**
- Consumes: `Track` (generated type), events `library:changed`, `playlists:changed`; command `list_tracks`.
- Produces: `ViewFilter.apply(tracks, view: ViewSpec): Track[]` for All, Recent (first seen within 30 days, FR-006-13), Liked, NeedsTags, Artist, Playlist; `TrackSorter.sort(tracks, key)`; `ArtistGrouper.group(tracks): ArtistEntry[]` merging names equal after normalization, sorted by count then name, plus `unknownCount` (FR-006-11, FR-006-12).

- [ ] **Step 1:** Tests for each class: counts per view on a fixture list of 20 tracks (AC-006-1 logic); each sort key orders as named, unknown artists last (AC-006-4 logic); "Sara Vahdat" and "sara  vahdat" group as one.
- [ ] **Step 2:** Run each test file, one command per file: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run each again: PASS.
- [ ] **Step 5:** Commit `feat(ui): library store, view filters, sorting and artist grouping`.

### Task 3: TrackSearch and performance check

**Files:**
- Create: `src/services/library/TrackSearch.ts`, `src/services/library/__tests__/TrackSearch.test.ts`, `src/services/library/__tests__/TrackSearch.perf.test.ts`, `src/services/library/__tests__/fixtures/generateTracks.ts`

**Interfaces:**
- Produces: `TrackSearch` built once per library change with a pre-normalized haystack per track (title, artist, album, file name, FR-006-9); `TrackSearch.filter(tracks, query): Track[]`.

- [ ] **Step 1:** Tests: `namdar` matches by artist and by raw file name (AC-006-2 logic); Arabic `ي` query finds Persian `ی` title; ZWNJ title found with a plain space (AC-006-3 logic). Perf test: 2,000 generated tracks, 20 queries typed letter by letter, each filter under 50 ms (AC-006-7, run on its own).
- [ ] **Step 2:** Run `pnpm vitest run src/services/library/__tests__/TrackSearch.test.ts --no-file-parallelism`, then the perf file the same way: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run both, one after the other: PASS.
- [ ] **Step 5:** Commit `feat(ui): instant search over normalized text`.

### Task 4: TracksView, TrackList, TrackRow, ViewHeader and Sidebar views

**Files:**
- Create: `src/views/TracksView.tsx`, `src/views/ArtistsView.tsx`, `src/components/TrackList.tsx`, `src/components/TrackRow.tsx`, `src/components/Badge.tsx`, `src/layout/ViewHeader.tsx`, `src/components/__tests__/TrackRow.test.tsx`, `src/components/__tests__/TrackList.test.tsx`, CSS files per component
- Modify: `src/layout/Sidebar.tsx` (views with counts, Needs tags count in warning color, FR-006-1), `src/layout/AppShell.tsx`

**Interfaces:**
- Consumes: `ViewFilter`, `TrackSorter`, `TrackSearch`, `ArtistGrouper`, `PlayerService.playContext(context, startId)` (spec 005 command `play_context`), `usePlayerStore` (current track, playing).
- Produces: header with label, title, "N tracks · total time", Play and Shuffle (FR-006-2); columns #, cover, title + badges + raw file name, artist link, date added, duration, heart, ⋯ (FR-006-3, FR-006-4); row click plays the view as a frozen `PlayContext`, clicking the playing row toggles (FR-006-5); empty states (FR-006-14); virtualised list above 2,000 rows (FR-006-16).

- [ ] **Step 1:** Tests: `TrackRow` renders `dir="auto"` on title and artist, shows "New", "Needs tags" and error badges from track flags; clicking calls `playContext` with the visible IDs in visible order; `TrackList` renders a virtual window (fewer DOM rows than tracks) when given 2,001 tracks.
- [ ] **Step 2:** Run each test file on its own: FAIL.
- [ ] **Step 3:** Implement, styled from `docs/design/prototype.html`.
- [ ] **Step 4:** Run each: PASS. Manual in `pnpm tauri dev`: AC-006-1 (counts against `sqlite3 ~/.local/share/dropify/library.db "select count(*) from tracks where missing_since is null"`, read-only), AC-006-5, mixed Persian/English screenshot at 1280 px saved to `specs/006-library-views-and-search/review/`.
- [ ] **Step 5:** Commit `feat(ui): track views, artist grid and sidebar counts`.

### Task 5: Context menu, multi-select, Properties, Show in folder, keyboard

**Files:**
- Create: `src/components/ContextMenu.tsx`, `src/components/TrackPropertiesDialog.tsx`, `src/services/library/Selection.ts`, `src/services/library/__tests__/Selection.test.ts`, `src/constants/shortcuts.ts`, `src/services/KeyboardShortcuts.ts`, `src/services/__tests__/KeyboardShortcuts.test.ts`, `src-tauri/src/commands/library.rs` (`show_in_folder`, `get_track_details` if not added by spec 003), `src-tauri/src/desktop/file_manager.rs` (`FileManager::show(path)` via the freedesktop `org.freedesktop.FileManager1.ShowItems` D-Bus call, falling back to `xdg-open` on the folder)
- Modify: `src/components/TrackRow.tsx`

**Interfaces:**
- Consumes: `play_next`, `enqueue`, `add_to_playlist`, `remove_from_playlist`, `show_in_folder`, `get_track_details`; `TagEditorDialog` (spec 003).
- Produces: ⋯ and right-click menu with the items of FR-006-6; Ctrl/Shift multi-select applying Play next, Add to queue, Add to playlist to all (FR-006-7); shortcuts Space, Ctrl+F, Enter, Shift+F10 / context-menu key, Esc (FR-006-15).

- [ ] **Step 1:** Tests: `Selection` handles click, Ctrl+click, Shift+click ranges; `KeyboardShortcuts` ignores Space while focus is in an input.
- [ ] **Step 2:** Run each test file on its own: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run each: PASS. Manual: AC-006-6 (Files opens with the file selected).
- [ ] **Step 5:** Commit `feat(ui): track context menu, multi-select and shortcuts`.

### Task 6: Sort per view, last view and scroll restore

**Files:**
- Create: `src/state/useUiStore.ts` (if not created by spec 001/008; otherwise modify), `src/services/UiPrefsService.ts`, `src/services/__tests__/UiPrefsService.test.ts`
- Modify: `src-tauri/src/types/settings.rs` (add `ui: UiPrefs { last_view: String, sort_by_view: HashMap<String, String>, scroll_by_view: HashMap<String, u32> }` with defaults), `src-tauri/src/settings/settings_store.rs`

**Interfaces:**
- Consumes: `get_settings`, `update_settings`, `settings:changed`.
- Produces: sort remembered per view (FR-006-8), last view and scroll position restored on start (FR-006-17) and after WebView re-creation (spec 009). Writes are debounced to one per second.

Note: the `ui` field (`UiPrefs`) is already recorded in `docs/design/interfaces.md`.

- [ ] **Step 1:** Test: `UiPrefsService` restores sort per view and last view from a mocked `get_settings`, and debounces `update_settings`.
- [ ] **Step 2:** Run `pnpm vitest run src/services/__tests__/UiPrefsService.test.ts --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement both sides.
- [ ] **Step 4:** Run: PASS. Manual: AC-006-4 (sort kept after switching views), AC-006-8 (restart returns to last view).
- [ ] **Step 5:** Commit `feat(ui): remember sort, view and scroll position`.

## Coverage

| Requirement | Task |
|---|---|
| FR-006-1 | 4 |
| FR-006-2 to FR-006-5, FR-006-14, FR-006-16 | 4 |
| FR-006-6, FR-006-7, FR-006-15 | 5 |
| FR-006-8 | 2, 6 |
| FR-006-9 | 3 |
| FR-006-10 | 1 |
| FR-006-11, FR-006-12, FR-006-13 | 2 |
| FR-006-17 | 6 |
| FR-006-18 | 4 (labels), all tasks |
| AC-006-1 | 2, 4 |
| AC-006-2, AC-006-3 | 1, 3 |
| AC-006-4 | 2, 6 |
| AC-006-5 | 4 |
| AC-006-6 | 5 |
| AC-006-7 | 3 |
| AC-006-8 | 6 |
