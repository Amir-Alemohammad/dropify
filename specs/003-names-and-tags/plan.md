# Spec 003 Track Names and Tags: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every track gets the best available title and artist: the file's tags first (read with `lofty`), then a cleaned-up guess from the raw Telegram file name, and the owner's own edits on top. Guesses are visibly marked (P7), tracks without a usable name are counted under "Needs tags", embedded covers are cached, and the tag editor saves edits in Dropify and, only when asked, into the file with a verified backup (ADR-0005, P2).

**Architecture:** `TagReader` implements spec 002's `TrackMetadataSource`: it reads tags with `lofty`, filters junk values with `JunkTagFilter`, gets the duration from `lofty`'s properties or, if missing, from a `symphonia` probe, and fills the guessed fields with `NameParser`. `NameParser` runs the cleanup steps of FR-003-3 and the split rules of FR-003-4, using `KnownArtists` (artist names from tags and overrides, compared through `TextNormalizer`). `CoverCache` extracts embedded covers to `cache_dir()/covers/<fingerprint>.jpg` at 256 px. Overrides live in the `overrides` table (migration 0001); `TrackMapper` (spec 002) already applies the display rule. `TagWriter` writes title and artist into the file only when `TagEdit.write_to_file` is true, with a backup in `cache_dir()/tag-backup/`, a re-read check and restore on failure. The UI's `TagEditorDialog` calls `TagService`.

**Tech Stack:** Rust, `lofty` (ID3v1/ID3v2/MP4/FLAC/Vorbis), `symphonia` (duration probe; same crate as spec 005), `image` (JPEG/PNG decode and resize to 256 px), `regex` (parser rules, compiled once with `std::sync::LazyLock`), `unicode-normalization`; UI React + TypeScript, Vitest. Versions pinned in `src-tauri/Cargo.toml` and `package.json` when added, each at least two weeks old.

**Spec:** `specs/003-names-and-tags/spec.md` (constitution P2, P6, P7, P9, P10; ADR-0005). Shared contract: `docs/design/interfaces.md`.

## Global Constraints

- Display order is override, then tags, then guessed name, then raw file name (ADR-0005), applied only in `TrackMapper`.
- `TagWriter` changes only the title and artist frames of one file, never renames it and never touches audio data (P2). It runs only from `save_tag_edit` with `write_to_file == true`.
- Tests use fixture copies in temp dirs; `TagWriter` tests write only into those copies (P2).
- Parser regexes and junk lists live in `constants/` (`constants/name_rules.rs`, `constants/junk_tags.rs`), not inside the parser file (P9).
- `TextNormalizer` is created here in `search/` because `KnownArtists` needs it; spec 006 extends it for search.
- Tests one file at a time: `cargo test --test <name> -- --test-threads=1`, `pnpm vitest run <file> --no-file-parallelism`.

### Carried from spec 001

- Consider setting the asset scope at runtime from `AppPaths::cache_dir().join("covers")` (`asset_protocol_scope().allow_directory`) so config and core cannot drift; check AC-001-7 here.

## Review Focus

1. **Parser false splits:** titles that legitimately contain " - " or start with a word that happens to be an artist name (Task 1).
2. **Persian and mixed text:** the parser keeps Persian text that is not after a `｜` and does not break joined letters when collapsing spaces (Task 1).
3. **Write safety:** a failed write (read-only file, disk full, unsupported tag type) restores the original byte-for-byte and keeps the override (Task 6).
4. **Encoding in old ID3v1/ID3v2.3 tags:** non-UTF-8 text does not show as mojibake; when undecodable it counts as missing (Task 3).
5. **Cover memory:** large embedded covers are decoded once and never kept in memory after caching (Task 4).

---

### Task 1: TextNormalizer, KnownArtists and NameParser

**Files:**
- Create: `src-tauri/src/search/{mod.rs,text_normalizer.rs}`, `src-tauri/src/metadata/{mod.rs,name_parser.rs,known_artists.rs}`, `src-tauri/src/types/guessed_name.rs`, `src-tauri/src/constants/name_rules.rs`, `src-tauri/tests/name_parser.rs`, `src-tauri/tests/text_normalizer.rs`

**Interfaces:**
- Produces: `TextNormalizer::normalize(&str) -> String` (lower case; Arabic `ي`/`ك` to Persian `ی`/`ک`; Arabic-Indic and Persian digits to 0-9; ZWNJ, `_` and `-` to space; strip diacritics and tatweel; collapse spaces). `KnownArtists::new(names)`, `replace(names)`, `match_prefix(&str) -> Option<String>` (longest known artist that the normalized name starts with, followed by a space). `GuessedName { title: Option<String>, artist: Option<String> }`. `NameParser::new(Arc<KnownArtists>)`, `parse(file_name) -> GuessedName` following FR-003-3 steps 1-8 and FR-003-4.

- [ ] **Step 1:** Write `tests/name_parser.rs` with one test per row of the spec's examples table, using a `KnownArtists` that contains "Rad Namdar":
  - `1779036482_Kavian - Lantern.mp3` → Kavian / Lantern
  - `Rad_Namdar_-_Mah [Qw8rT5nBc2e].mp3` → Rad Namdar / Mah
  - `01. Old Harbor, Kavian - SIREN11 (feat. Kavian).m4a` → Old Harbor, Kavian / SIREN11 (feat. Kavian)
  - `1671830492_Darya - Darya - Sepideh (feat. Nima Roo).mp3` → Darya / Sepideh (feat. Nima Roo)
  - `Rad_Namdar_Gole_Sorkh_｜_OFFICIAL_TRACK_راد_نامدار_گل_سرخ_kP4zWq8Ye.m4a` → Rad Namdar / Gole Sorkh
  - `Darya - Parvaz I Official Audio [mXk3J9aL-d7].m4a` → Darya / Parvaz
  - `Shabe Barooni-1473829015.mp3` → none / Shabe Barooni
  - `3095571846.mp3` → none / none

  Plus: `@NewTracks - Rooya - Quiet Storm.mp3` → Rooya / Quiet Storm; `Pedalzani Dar Baran (320).mp3` → none / Pedalzani Dar Baran; `Rad_Namdar_ft._ [Hv2pRz6QyUo].mp3` → Rad Namdar / none; `Hinata - 044K -.mp3` → Hinata / 044K; `20481_1760224581337.mp3` → none / none.
- [ ] **Step 2:** Write `tests/text_normalizer.rs`: `ي`/`ی`, `ك`/`ک`, `۱۲۳`/`123`, ZWNJ/space and `Rad_Namdar`/`rad namdar` normalize equal.
- [ ] **Step 3:** Run each alone: FAIL. Implement. Run each: PASS (AC-003-1).
- [ ] **Step 4:** Commit `feat(metadata): name parser and text normalizer`.

### Task 2: JunkTagFilter

**Files:**
- Create: `src-tauri/src/metadata/junk_tag_filter.rs`, `src-tauri/src/constants/junk_tags.rs`, `src-tauri/tests/junk_tag_filter.rs`

**Interfaces:**
- Produces: `JunkTagFilter::clean_title(value, file_stem) -> Option<String>` and `clean_artist(value) -> Option<String>`: `None` for empty or whitespace, title equal to the file stem (normalized), digits only, URLs, Telegram handles (`@name`), and the defaults list (`Unknown`, `Unknown Artist`, `Track 1`…`Track 99`, `<unknown>`) (FR-003-2).

- [ ] **Step 1:** Tests for each rule, and that a real value such as "Nightfall" passes through trimmed.
- [ ] **Step 2:** Run alone: FAIL. Implement. Run: PASS.
- [ ] **Step 3:** Commit `feat(metadata): junk tag filter`.

### Task 3: TagReader

**Files:**
- Create: `src-tauri/src/metadata/{tag_reader.rs,duration_probe.rs}`, `src-tauri/tests/tag_reader.rs`
- Modify: `src-tauri/src/app/app_builder.rs` (production `TrackMetadataSource` is `TagReader`), `src-tauri/src/library/library_service.rs` (refreshes `KnownArtists` from tag and override artists after each scan)

**Interfaces:**
- Consumes: `TrackMetadataSource` and `TrackMetadata` (spec 002).
- Produces: `TagReader::new(Arc<KnownArtists>)` implementing `read(abs_path, file_name) -> Result<TrackMetadata, AppError>`: title, artist, album (album artist and track number read but only album stored in the first release), `has_cover`, bitrate, `duration_ms` from `lofty` properties or `DurationProbe` (symphonia) when zero (FR-003-1, FR-003-12), `guessed_title`/`guessed_artist` from `NameParser` always filled so the editor can show them.

- [ ] **Step 1:** Write `tests/tag_reader.rs` on fixture copies: `tagged.mp3` gives Nightfall / Sara Vahdat from tags even though the file name says "tagged" (AC-003-2); `junk-title.mp3` gives no tag title and the parser's guess is used by `TrackMapper` (AC-003-3); `named/1779036482_Kavian - Lantern.mp3` gives guessed Kavian / Lantern; every format fixture has `duration_ms` within 100 ms of 3,000; `cover.m4a` has `has_cover == true`; `truncated.mp3` returns `AppError::Decode` or a zero duration without panicking.
- [ ] **Step 2:** Run alone: FAIL. Implement. Run: PASS.
- [ ] **Step 3:** Commit `feat(metadata): tag reader`.

### Task 4: CoverCache

**Files:**
- Create: `src-tauri/src/metadata/cover_cache.rs`, `src-tauri/tests/cover_cache.rs`
- Modify: `src-tauri/src/library/library_scanner.rs` (after reading metadata with `has_cover`, call `CoverCache::ensure`), `src-tauri/src/library/track_mapper.rs` (sets `Track.cover_path` to the cached file when it exists), `src-tauri/src/constants/limits.rs` (`COVER_SIZE_PX = 256`)

**Interfaces:**
- Produces: `CoverCache::new(cache_dir)`, `ensure(fingerprint, abs_path) -> Result<Option<PathBuf>, AppError>` (extracts the front cover, or the first picture, with `lofty`; resizes to fit 256 px; writes JPEG quality 85; skips work if the file exists), `path_for(fingerprint) -> PathBuf` (FR-003-11).

- [ ] **Step 1:** Tests: `cover.m4a` produces `<fingerprint>.jpg` no larger than 256 px; a second call does not rewrite it (mtime unchanged); `tone-cbr.mp3` returns `None` and writes nothing.
- [ ] **Step 2:** Run alone: FAIL. Implement. Run: PASS.
- [ ] **Step 3:** Commit `feat(metadata): embedded cover cache`.

*(Spec 002 Tasks 6-8 are built at this point.)*

### Task 5: Overrides, track details and the tag-edit commands

**Files:**
- Create: `src-tauri/src/library/override_repository.rs`, `src-tauri/src/types/{tag_edit.rs,track_details.rs}`, `src-tauri/src/commands/tags.rs`, `src-tauri/tests/tag_edit.rs`
- Modify: `src-tauri/src/library/library_service.rs` (`save_tag_edit`, `reset_tag_edit`, `track_details`), `src-tauri/src/app/app_builder.rs`

**Interfaces:**
- Produces: `OverrideRepository`: `upsert(track_id, title, artist)`, `delete(track_id)`, `mark_written(track_id, now)`. `TrackDetails { track: Track, abs_path, size, bitrate, tag_title, tag_artist, guessed_title, guessed_artist, override_title, override_artist }`. Commands `get_track_details(id)`, `save_tag_edit(TagEdit) -> Track` (override saved first, then optional file write via Task 6, then `library:changed` and a `KnownArtists` refresh), `reset_tag_edit(id) -> Track` (FR-003-8, FR-003-10).

- [ ] **Step 1:** Write `tests/tag_edit.rs` with an in-memory database and a scanned temp folder: saving title and artist on a needs-tags track clears `needs_tags`, sets both sources to `Override`, and survives a rescan (AC-003-4 core part); an empty field in the edit removes that override field only; `reset_tag_edit` returns to the tag or guessed value with the right source (AC-003-7).
- [ ] **Step 2:** Run alone: FAIL. Implement. Run: PASS.
- [ ] **Step 3:** Commit `feat(metadata): tag overrides and edit commands`.

### Task 6: TagWriter with backup and verification

**Files:**
- Create: `src-tauri/src/metadata/tag_writer.rs`, `src-tauri/tests/tag_writer.rs`
- Modify: `src-tauri/src/library/library_service.rs` (calls `TagWriter` when `write_to_file`), `src-tauri/src/errors/app_error.rs` (`TagWrite { reason }` messages)

**Interfaces:**
- Produces: `TagWriter::new(backup_dir)`, `write_title_artist(abs_path, title, artist) -> Result<(), AppError>`: copy to `backup_dir/<file name>.<timestamp>`; write only title and artist with `lofty` into the file's primary tag type (creating an ID3v2.4 tag for MP3 or an MP4 `ilst` for M4A if missing); re-read and decode the first packet with symphonia; compare tags; delete the backup on success; on any failure copy the backup back, delete it, and return `AppError::TagWrite` (FR-003-9). The override from Task 5 is kept either way; the UI message for a read-only file is "Couldn't save into the file: it is read-only. Your change is saved in Dropify."

- [ ] **Step 1:** Write `tests/tag_writer.rs` on temp copies: writing to `tagged.mp3` changes title and artist, keeps album and the audio frames (compare bytes after the ID3 header with the original), keeps the file name, and leaves the backup folder empty (AC-003-5 core part); writing to `tone.m4a` works the same; a read-only copy returns `TagWrite` with the read-only reason and its bytes are unchanged (AC-003-6); a simulated failure after the write (test hook that corrupts the re-read) restores the original bytes.
- [ ] **Step 2:** Run alone: FAIL. Implement. Run: PASS.
- [ ] **Step 3:** Commit `feat(metadata): tag writer with backup and verification`.

### Task 7: Tag editor dialog and needs-tags indicators

**Files:**
- Create: `src/services/TagService.ts`, `src/components/TagEditorDialog.tsx`, `src/components/__tests__/TagEditorDialog.test.tsx`, `src/components/GuessedHint.tsx`, `src/styles/dialog.css`
- Modify: `src/layout/Sidebar.tsx` (Needs tags count in `--warn` when above 0, FR-003-6), `src/constants/labels.ts`

**Interfaces:**
- Consumes: commands `get_track_details`, `save_tag_edit`, `reset_tag_edit`; `useLibraryStore`.
- Produces: `TagEditorDialog({ trackId, onClose })` with the raw file name (read-only), Title and Artist (`dir="auto"`, artist suggestions from library artists via `<datalist>`), a "guessed" hint next to fields whose current source is `Guess` (FR-003-5), "Also save into the file" unchecked by default, Save, Cancel, Reset to file; Esc cancels; errors from `TagWrite` show inline and the dialog closes only on success (FR-003-7). `TagService.save(edit)`, `reset(id)`, `details(id)`.

- [ ] **Step 1:** Write `TagEditorDialog.test.tsx` with a mocked `TagService`: the checkbox starts unchecked; Save sends `write_to_file: false` by default; the guessed hint shows for a `Guess` field; Esc closes without saving; a `TagWrite` error is shown and the dialog stays open.
- [ ] **Step 2:** Run alone: FAIL. Implement. Run: PASS.
- [ ] **Step 3:** Commit `feat(ui): tag editor dialog`.

### Task 8: In-app checks

- [ ] **Step 1:** Point `watched_folder` at a temp copy of the fixtures. Edit `3095571846`-style untagged fixture copy (`named/…` or a copy named `3095571846.mp3`): it leaves "Needs tags", row and player bar update at once, and the change survives restart and Rescan (AC-003-4).
- [ ] **Step 2:** Save with "Also save into the file" on a copy of `tagged.mp3`; check with `ffprobe -show_format` that title and artist changed, the file plays in `mpv`, the name is unchanged and `~/.cache/dropify/tag-backup/` is empty (AC-003-5).
- [ ] **Step 3:** `chmod a-w` a copy and save into the file: the message from AC-003-6 shows and the override stays (AC-003-6).
- [ ] **Step 4:** "Reset to file" restores the tag or guessed name (AC-003-7). `cover.m4a` shows its cover in the list (AC-003-8; the player bar part after spec 008).
- [ ] **Step 5:** On the real folder (read-only, no edits saved into files): count Needs tags and note it in `tasks.md`. Restore `watched_folder`. Commit `docs(003): record in-app checks`.

## Coverage

| AC | Task |
|---|---|
| AC-003-1 | 1 |
| AC-003-2 | 3 |
| AC-003-3 | 2, 3 |
| AC-003-4 | 5, 7, 8 |
| AC-003-5 | 6, 8 |
| AC-003-6 | 6, 8 |
| AC-003-7 | 5, 8 |
| AC-003-8 | 4, 8 |

FR-003-1, FR-003-12: Task 3. FR-003-2: Task 2. FR-003-3, FR-003-4: Task 1. FR-003-5: spec 002 Task 4 (`TrackMapper`) and Task 7. FR-003-6: spec 002 Task 4 and Task 7. FR-003-7: Task 7. FR-003-8, FR-003-10: Task 5. FR-003-9: Task 6. FR-003-11: Task 4.
