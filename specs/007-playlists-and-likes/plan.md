# Spec 007 Playlists and Likes: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Likes on every track (row and player bar) with a Liked view, and named, ordered playlists the owner creates, fills, reorders, renames and deletes, all stored in the library database and surviving a file going missing and coming back.

> Note (R53, spec 005): this spec's migration is `0004_playlists_likes.sql` (register it as version 4), because spec 005 took 0002 and 0003 first; read 0002 below as 0004.

**Architecture:** Migration `0002_playlists_likes.sql` adds `likes`, `playlists` and `playlist_items`. `LikeRepository` and `PlaylistRepository` hold the SQL; `PlaylistService` is the facade the commands call and the only place that emits `playlists:changed` and `library:changed` (for like changes). Likes and playlist items reference `tracks.id`, so the fingerprint restore of spec 002 (same `id` comes back) keeps them. Missing tracks stay in `playlist_items`; `TrackRepository` already hides them, and `PlaylistService` filters them out of the `track_ids` it returns. The UI uses `PlaylistService` (TS) and `usePlaylistStore`; the Playlist view is `TracksView` with a playlist `ViewSpec`.

**Tech Stack:** Rust (`rusqlite`), Tauri 2 commands and events, React + TypeScript, Zustand, native HTML5 drag and drop (no extra library), Vitest.

**Spec:** `specs/007-playlists-and-likes/spec.md` (constitution P2, P5, P6, P9, P10; ADR-0006). Contract: `docs/design/interfaces.md`.

## Global Constraints

- Only `Database` opens the database; repositories receive `&Database` (interfaces.md).
- Deleting a playlist removes rows only; no file is touched (P2).
- Playlist names: 1-80 characters after trimming, any script, rendered with `dir="auto"` (FR-007-2, P6). Duplicate names allowed (FR-007-3).
- Positions are dense integers starting at 0; every reorder rewrites positions in one transaction.
- Commands are thin (parse, call `PlaylistService`, map `AppError`); SQL lives only in repositories (P9).
- No `confirm()`-style system dialogs: confirmations are inline (`ConfirmInline`).
- Tests: `cargo test --test <name> -- --test-threads=1`; `pnpm vitest run <file> --no-file-parallelism` (P10). Fixtures from `src-tauri/tests/fixtures/audio/`, never the real Telegram folder.

### Carried from spec 001

- `ViewHeader`'s title must use `BidiText` once it shows playlist names.

### Carry-forward from spec 008

- Spec 006 Task 2 left the playlist views as a `ViewSpec` (`{ id: "playlist", trackIds }`, `src/types/view.ts`) with no playlist store: this spec wires the playlist views and the `playlists:changed` subscription (R78).
- `src/hooks/useRowReorder.ts` already exists (spec 008 Task 4, R72): drag a row onto another, or Alt+Up / Alt+Down on a focused row, with an announced result via `describeMove`. Task 5 reuses and extends it for the playlist view instead of creating it; the Task 5 test file `useRowReorder.test.ts` becomes additions to `src/hooks/__tests__/useRowReorder.test.tsx`.
- Spec 006 also hands this spec (R78) three more pieces, all rendered by 006 as disabled or missing: (1) the like heart on every track row (`TrackRow`, tooltip `TRACK_ROW_LABELS.arrivesWithPlaylists`): wire it to `toggle_like` and remove the disabled state; (2) the track menu's "Add to playlist" item (`CONTEXT_MENU_LABELS.addToPlaylist`, built in `TrackMenuItems`): enable it and add the playlist picker; (3) the missing "Remove from this playlist" menu item, which exists only inside a playlist view (deferred T5 m-1), so `TrackMenuItems.build` needs the open view's kind.
- The like heart in the player bar (`NowPlaying`) is rendered disabled (`aria-disabled`, tooltip "Likes arrive with playlists") until this spec (R69). Task 3 or 4 wires it to `PlaylistService.toggle_like` and removes the disabled state.

## Review Focus

1. **Missing and restored tracks:** a liked track in two playlists goes missing, is hidden everywhere, and returns with like and positions intact (Task 1, Task 2).
2. **Reorder correctness:** moving the last item to the top, and the first to the bottom, leaves positions dense and the order right after a restart (Task 2, Task 5).
3. **Duplicates:** single add asks, multi add skips and counts (Task 2, Task 4).
4. **Event consistency:** a like changes the heart in every row, the player bar and the Liked count at once (Task 3).

---

### Task 1: Migration 0002 and LikeRepository

**Files:**
- Create: `src-tauri/src/db/migrations/0002_playlists_likes.sql`, `src-tauri/src/playlists/mod.rs`, `src-tauri/src/playlists/like_repository.rs`, `src-tauri/tests/like_repository.rs`
- Modify: `src-tauri/src/db/` migration list (register 0002), `src-tauri/src/lib.rs` (declare `playlists`)

**Interfaces:**
- Produces: tables `likes(track_id PK REFERENCES tracks(id) ON DELETE CASCADE, liked_at INTEGER)`, `playlists(id PK, name TEXT NOT NULL, created_at INTEGER, position INTEGER)`, `playlist_items(playlist_id REFERENCES playlists(id) ON DELETE CASCADE, track_id REFERENCES tracks(id) ON DELETE CASCADE, position INTEGER, PRIMARY KEY(playlist_id, position))`. `LikeRepository::new(db)`, `toggle(id) -> bool`, `is_liked(id) -> bool`, `liked_ids_newest_first() -> Vec<TrackId>`.
- Consumes: `Database`, `Migrator`, `TrackId`.

- [ ] **Step 1:** Test: after `Migrator` runs on a temp database, 0002 is applied; toggling a track twice returns true then false; `liked_ids_newest_first` orders by `liked_at` desc; a track marked missing keeps its like row.
- [ ] **Step 2:** Run `cargo test --test like_repository -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement migration and repository.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(playlists): likes table and LikeRepository`.

### Task 2: PlaylistRepository and PlaylistService

**Files:**
- Create: `src-tauri/src/playlists/playlist_repository.rs`, `src-tauri/src/playlists/playlist_service.rs`, `src-tauri/src/types/add_result.rs`, `src-tauri/src/constants/limits.rs` entry `PLAYLIST_NAME_MAX = 80`, `src-tauri/tests/playlist_service.rs`
- Modify: `src-tauri/src/types/mod.rs`, `src-tauri/src/app/` (`AppState` gets `Arc<PlaylistService>`)

**Interfaces:**
- Produces: `PlaylistRepository` (`create`, `rename`, `delete`, `list`, `items`, `append`, `remove_at`, `move_item`, `move_playlist`); `PlaylistService` with `toggle_like(id) -> Track`, `list() -> Vec<Playlist>` (present tracks only), `create(name)`, `rename(id, name)`, `delete(id)`, `add(playlist_id, ids, allow_duplicates) -> AddResult { added, skipped_duplicates }`, `remove(playlist_id, index)`, `move_item(playlist_id, from, to)`, `move_playlist(from, to)`. Validation errors as `AppError` code `invalid_name`.
- Consumes: `LikeRepository`, `TrackRepository` (present track ids, `Track` by id), `EventEmitter` (`playlists:changed`, `library:changed`).

- [ ] **Step 1:** Tests: name trimmed, empty and 81-character names rejected, Persian name accepted, two playlists with the same name allowed (FR-007-2, FR-007-3); add of one existing track with `allow_duplicates=false` adds 0 and reports 1 skipped, with `true` adds it (FR-007-4); multi add skips duplicates; `move_item(3,0)` and `move_item(0,3)` keep dense positions (FR-007-5); `move_playlist` reorders (FR-007-7); `delete` removes rows and leaves `tracks` untouched (FR-007-6); a missing track is excluded from `list()` but its row remains and reappears after restore (FR-007-8).
- [ ] **Step 2:** Run `cargo test --test playlist_service -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement; each mutating method runs in one transaction and emits `playlists:changed`.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(playlists): PlaylistRepository and PlaylistService`.

### Task 3: Commands and Liked view

**Files:**
- Create: `src-tauri/src/commands/playlists.rs`, `src/services/PlaylistService.ts`, `src/state/usePlaylistStore.ts`, `src/services/__tests__/PlaylistService.test.ts`
- Modify: `src-tauri/src/app/` (register commands), `src/components/TrackRow.tsx` and `src/layout/PlayerBar.tsx` (heart calls `toggle_like`), `src/constants/views.ts` (Liked `ViewSpec`: `liked` tracks, sorted by liked time desc by default, other sorts allowed)

**Interfaces:**
- Produces: commands `toggle_like`, `list_playlists`, `create_playlist`, `rename_playlist`, `delete_playlist`, `add_to_playlist`, `remove_from_playlist`, `move_in_playlist`, `move_playlist`. TS `PlaylistService` class methods with the same names, via `TauriBridge`. `usePlaylistStore` subscribes to `playlists:changed`.
- Consumes: `useLibraryStore` (updated by `library:changed`), `TracksView`, `ViewSpec`.

- [ ] **Step 1:** Vitest: `PlaylistService` calls `TauriBridge.invoke` with the right command names and args (bridge mocked); the store replaces its list on a `playlists:changed` event.
- [ ] **Step 2:** Run `pnpm vitest run src/services/__tests__/PlaylistService.test.ts --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement commands, service, store, heart wiring, Liked view spec.
- [ ] **Step 4:** Run: PASS. Manual: like from the player bar; the track tops Liked and every heart fills (AC-007-1).
- [ ] **Step 5:** Commit `feat(playlists): like commands, Liked view and playlist store`.

### Task 4: Sidebar playlists, create inline, Add to playlist menu

**Files:**
- Create: `src/layout/SidebarPlaylists.tsx`, `src/components/NewPlaylistInput.tsx`, `src/components/__tests__/NewPlaylistInput.test.tsx`
- Modify: `src/layout/Sidebar.tsx`, `src/components/ContextMenu.tsx` ("Add to playlist" submenu with "New playlist…", "Remove from this playlist" in playlist views), `src/components/ConfirmInline.tsx` (used for "Already in <playlist>. Add again?")

**Interfaces:**
- Produces: inline name field (Create, Esc cancels, 1-80 characters, `dir="auto"`); toast "Added N to <playlist>" with skipped count; sidebar list draggable to reorder (`move_playlist`).
- Consumes: `PlaylistService`, `usePlaylistStore`, `useUiStore` (toasts).

- [ ] **Step 1:** Vitest: `NewPlaylistInput` disables Create for empty or 81-character input, calls `create_playlist` on Enter, cancels on Esc.
- [ ] **Step 2:** Run `pnpm vitest run src/components/__tests__/NewPlaylistInput.test.tsx --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement components and menu entries.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(playlists): sidebar playlists, inline create and add-to-playlist menu`.

### Task 5: Playlist view: header actions, reorder, delete

**Files:**
- Create: `src/views/PlaylistHeaderActions.tsx`, `src/hooks/useRowReorder.ts`, `src/hooks/__tests__/useRowReorder.test.ts`
- Modify: `src/constants/views.ts` (playlist `ViewSpec`: own order, sort control hidden), `src/views/TracksView.tsx` (drag handles and Alt+Up / Alt+Down only for playlist views)

**Interfaces:**
- Produces: Play, Shuffle, Rename (inline), Delete with `ConfirmInline` "Delete <name>? Tracks stay in your library."; drag and drop and Alt+Up/Down call `move_in_playlist`.
- Consumes: `PlaylistService`, `PlayerService.play_context` with `ContextKind::Playlist { id }`.

- [ ] **Step 1:** Vitest: `useRowReorder` maps Alt+ArrowUp on index 2 to `move(2,1)`, ignores index 0, and maps a drop to `move(from,to)`.
- [ ] **Step 2:** Run `pnpm vitest run src/hooks/__tests__/useRowReorder.test.ts --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run: PASS. Manual in `pnpm tauri dev` with the fixture folder: AC-007-2 (create, add 4 from different views, drag 4th to top, restart), AC-007-3 (Persian rename), AC-007-4 (delete with confirmation, tracks remain), AC-007-5 (move a liked fixture copy out of the test folder and back, rescan).
- [ ] **Step 5:** Commit `feat(playlists): playlist view actions and reordering`; update `tasks.md` and the README status row.
