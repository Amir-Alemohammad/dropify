# Spec 000 Project Setup: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** An empty Dropify app that opens a 1200 x 760 window titled "Dropify" with the prototype's shell, built on Tauri 2 with a Rust core and a React + TypeScript UI, with the folder layout, shared types, error type, logging, settings file, audio test fixtures and one-file-at-a-time developer commands that every later spec relies on.

**Architecture:** The Tauri app lives in the repository root (`src-tauri/` and `src/`). `main.rs` calls `dropify_lib::run()`; `lib.rs` declares modules and hands off to `AppBuilder`, which creates `AppPaths`, `SettingsStore`, `EventEmitter` and the logger, stores them in `AppState`, and registers commands from `commands/`. Shared types derive `ts_rs::TS` and are exported to `src/types/generated/` by a dedicated test (`cargo test --test export_types`). The UI talks to the core only through `TauriBridge` and the service classes in `src/services/`.

**Tech Stack:** Rust stable 1.98 (pinned in `rust-toolchain.toml`), Tauri 2, `serde`, `thiserror`, `tracing` + `tracing-subscriber` + `tracing-appender`, `ts-rs`, `toml`, `directories` (XDG paths); Node 23, pnpm, Vite, React 18, TypeScript 5, Zustand, Vitest, ESLint + Prettier. Exact versions are pinned in Task 1's `Cargo.toml` and `package.json`, each at least two weeks old. Later specs add `rusqlite` (bundled), `lofty`, `symphonia`, `rodio`, `notify` 6+, `mpris-server`.

**Spec:** `specs/000-project-setup/spec.md` (constitution P2, P3, P4, P5, P9, P10, P11; ADR-0002, ADR-0003). Shared contract: `docs/design/interfaces.md`.

## Global Constraints

- Folder layout exactly as `docs/design/interfaces.md` and spec 000 FR-000-2 / FR-000-3. Empty folders get a `mod.rs` (Rust) or are created when their first file arrives (UI); no placeholder code.
- `main.rs` contains only `fn main() { dropify_lib::run() }` plus the Windows subsystem attribute that Tauri generates.
- Clean code (P9): one struct or class per file, types in `types/`, constants in `constants/`, helpers in their own files.
- Tests (P10): `cargo test --test <name> -- --test-threads=1` and `pnpm vitest run <file> --no-file-parallelism`. No script runs the whole suite. `package.json` has no plain `test` script that runs everything.
- No network at runtime (P3): no remote fonts, no updater plugin, no telemetry.
- App identifier `app.dropify.Dropify` (proposed, spec 000 open question); product name `Dropify`; binary `dropify`.
- No test reads or writes `~/Downloads/Telegram Desktop` (P2).

## Review Focus

1. **Type drift:** a Rust type change without regenerating TypeScript must fail lint or type-check, not pass silently (Task 3).
2. **Error shape:** every command error reaches the UI as `{ code, message }`, never a bare string or a panic (Task 3).
3. **Log privacy:** logs hold app events and file names only, no file contents (Task 4).
4. **WebKitGTK, not Chromium:** the shell renders correctly in the real Tauri window, not only in a browser (Task 5).
5. **Memory baseline:** idle resident memory of the empty app is recorded so later specs can see growth (Task 5).

---

### Task 1: Scaffold Tauri 2 app, toolchain and lint

**Files:**
- Create: `rust-toolchain.toml` (channel `1.98.1`, components `rustfmt`, `clippy`), `package.json` (`packageManager: pnpm@<version>`, `engines.node`), `pnpm-lock.yaml`, `vite.config.ts`, `tsconfig.json`, `index.html`, `src/main.tsx`, `src/App.tsx`, `.eslintrc.cjs` (or `eslint.config.js`), `.prettierrc`, `src-tauri/Cargo.toml` (package `dropify`, lib `dropify_lib`, edition 2021), `src-tauri/tauri.conf.json`, `src-tauri/build.rs`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`
- Modify: `.gitignore` (already ignores `node_modules/`, `dist/`, `src-tauri/target/`, `src-tauri/gen/`, `*.db`, `*.log`)

**Interfaces:**
- Produces: scripts `dev` (`tauri dev`), `build` (`tauri build`), `lint` (`eslint . && prettier --check . && tsc --noEmit`), `lint:rust` (`cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings && cargo fmt --manifest-path src-tauri/Cargo.toml --check`), `test:ui` (`vitest run --no-file-parallelism`, always called with one file), `types` (`cargo test --manifest-path src-tauri/Cargo.toml --test export_types -- --test-threads=1`).
- Window config (FR-000-10): title `Dropify`, 1200 x 760, min 400 x 600, system decorations.

- [ ] **Step 1:** Scaffold with `pnpm create tauri-app` settings equivalent to React + TypeScript + Vite, then move files to the layout above; pin every dependency to an exact version at least two weeks old (no `^` or `~`).
- [ ] **Step 2:** Run `pnpm lint` and `pnpm lint:rust`: expect PASS on the scaffold (AC-000-4).
- [ ] **Step 3:** Run `pnpm dev`: the window opens titled "Dropify" at 1200 x 760 (part of AC-000-1).
- [ ] **Step 4:** Commit `chore: scaffold tauri 2 app with react and typescript`.

### Task 2: Core module skeleton, AppPaths and AppBuilder

**Files:**
- Create: `src-tauri/src/app/{mod.rs,app_state.rs,app_builder.rs}`, `src-tauri/src/paths/{mod.rs,app_paths.rs}`, `src-tauri/src/constants/{mod.rs,paths.rs,limits.rs,formats.rs,events.rs,timing.rs}`, empty `mod.rs` for `commands/`, `events/`, `settings/`, `errors/`, `types/`, `db/`, `library/`, `metadata/`, `watcher/`, `player/`, `playlists/`, `search/`, `desktop/`, `src-tauri/tests/common/mod.rs`, `src-tauri/tests/app_paths.rs`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**
- Produces: `AppPaths::from_env() -> AppPaths` and `AppPaths::with_root(root: &Path) -> AppPaths` (for tests), with `data_dir()` (`~/.local/share/dropify`), `config_dir()` (`~/.config/dropify`), `state_dir()` (`~/.local/state/dropify`), `cache_dir()` (`~/.cache/dropify`), `ensure_dirs() -> Result<(), AppError>`. `AppState { paths, settings, events }` (grows in later specs). `AppBuilder::new().build(tauri::Builder) -> tauri::Builder`. `tests/common::TempHome` (temp dir with XDG variables set).

- [ ] **Step 1:** Write `tests/app_paths.rs`: with `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, `XDG_CACHE_HOME` pointing into a temp dir, the four paths end in `dropify` under each; without them they fall back to `~/.local/share` and so on; `ensure_dirs` creates all four.
- [ ] **Step 2:** Run `cargo test --test app_paths -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement `AppPaths`, the constants files, the module skeleton and `AppBuilder`; `main.rs` holds only the `run()` call (AC-000-2).
- [ ] **Step 4:** Run the test: PASS. Run `pnpm lint:rust`: PASS.
- [ ] **Step 5:** Commit `feat(core): module skeleton, app paths and app builder`.

### Task 3: AppError, shared types export and the app_version command

**Files:**
- Create: `src-tauri/src/errors/{mod.rs,app_error.rs}`, `src-tauri/src/types/{mod.rs,app_error_payload.rs}`, `src-tauri/src/commands/{mod.rs,app.rs}`, `src-tauri/tests/app_error.rs`, `src-tauri/tests/export_types.rs`, `src/services/TauriBridge.ts`, `src/services/AppService.ts`, `src/services/__tests__/TauriBridge.test.ts`, `src/types/generated/.gitkeep`
- Modify: `src-tauri/src/lib.rs`, `src-tauri/src/app/app_builder.rs`, `src/App.tsx`

**Interfaces:**
- Produces: `AppError` (variants `Io`, `Database`, `NotFound`, `InvalidInput`, `Decode`, `TagWrite`, `Folder`, `Internal`; `code()` returns a stable snake_case string; serialises to `AppErrorPayload { code, message }`). Command `app_version() -> Result<String, AppError>` returning `CARGO_PKG_VERSION`. `export_types` test writes every `#[ts(export)]` type to `src/types/generated/`. `TauriBridge.invoke<T>(cmd, args)` rejects with a typed `AppErrorPayload`; `TauriBridge.listen<T>(event, handler)` returns an unsubscribe function. `AppService.version()`.

- [ ] **Step 1:** Write `tests/app_error.rs` (each variant serialises to `{ code, message }` with the expected code) and `TauriBridge.test.ts` (a mocked `invoke` rejection with `{ code, message }` surfaces as `AppErrorPayload`; a non-object rejection becomes `{ code: "internal", message }`).
- [ ] **Step 2:** Run `cargo test --test app_error -- --test-threads=1` and `pnpm vitest run src/services/__tests__/TauriBridge.test.ts --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Implement `AppError`, `AppErrorPayload`, `app_version`, `TauriBridge`, `AppService`; show the version in a small "About" line in the shell (AC-000-5).
- [ ] **Step 4:** Run `pnpm types`: `src/types/generated/AppErrorPayload.ts` appears. Add a field to `AppErrorPayload`, rerun, see the TS file change, then revert (AC-000-3). Add `tsc --noEmit` failure check: a UI file using a removed field fails `pnpm lint`.
- [ ] **Step 5:** Both tests PASS; `pnpm lint` and `pnpm lint:rust` PASS.
- [ ] **Step 6:** Commit `feat(core): app error type, ts type export and app_version command`.

### Task 4: Logging and SettingsStore

**Files:**
- Create: `src-tauri/src/app/logger.rs` (struct `Logger` with `init(paths) -> Result<LoggerGuard, AppError>`), `src-tauri/src/settings/{mod.rs,settings_store.rs}`, `src-tauri/src/types/{settings.rs,theme_choice.rs}`, `src-tauri/src/commands/settings.rs`, `src-tauri/tests/settings_store.rs`, `src-tauri/tests/logger.rs`, `src/services/SettingsService.ts`
- Modify: `src-tauri/src/app/app_builder.rs`, `src-tauri/src/app/app_state.rs`

**Interfaces:**
- Produces: `Logger::init` writes to `state_dir()/dropify.log`, daily rotation, keeps 7 files (FR-000-6), first line `Dropify <version> starting`. `SettingsStore::load(paths) -> SettingsStore` (defaults from `docs/design/interfaces.md`: watched folder `~/Downloads/Telegram Desktop`, theme System, keep playing true, notify new downloads true, notify now playing false, tray true, inhibit suspend true), `get() -> Settings`, `update(Settings) -> Result<Settings, AppError>` (atomic write: temp file then rename). Commands `get_settings`, `update_settings`; event `settings:changed`.

- [ ] **Step 1:** Write `tests/settings_store.rs` (missing file gives defaults; update persists and reloads; a corrupt TOML file is renamed to `settings.toml.bad` and defaults are used) and `tests/logger.rs` (after `init` in a temp state dir, the log file exists and its first line contains the version).
- [ ] **Step 2:** Run each test file alone: FAIL.
- [ ] **Step 3:** Implement `Logger`, `SettingsStore`, the two commands and `SettingsService`.
- [ ] **Step 4:** Run each test file alone: PASS. Start the app and confirm `~/.local/state/dropify/dropify.log` has the start line (AC-000-6).
- [ ] **Step 5:** Commit `feat(core): logging and settings store`.

### Task 5: Empty shell UI, EventEmitter and memory baseline

**Files:**
- Create: `src-tauri/src/events/{mod.rs,event_emitter.rs}`, `src/layout/{AppShell.tsx,Sidebar.tsx,ViewHeader.tsx,PlayerBar.tsx}`, `src/state/useUiStore.ts`, `src/layout/__tests__/AppShell.test.tsx`
- Modify: `src/App.tsx`, `src-tauri/src/app/app_state.rs`

**Interfaces:**
- Produces: `EventEmitter::emit<T: Serialize>(name: &str, payload: &T)` (logs and swallows emit errors when no window exists, so the core works with the window closed, P5). `AppShell` renders sidebar, header and player bar areas with placeholder text only; styling arrives in spec 001.

- [ ] **Step 1:** Write `AppShell.test.tsx` (renders regions with roles `navigation`, `main`, `contentinfo`).
- [ ] **Step 2:** Run it alone: FAIL. Implement. Run: PASS.
- [ ] **Step 3:** `pnpm dev`: the window shows the three regions (AC-000-1). Measure idle RSS with `ps -o rss= -C dropify` after 1 minute and write it in `tasks.md` Notes as the baseline (P4).
- [ ] **Step 4:** Commit `feat(ui): empty app shell and event emitter`.

### Task 6: Audio test fixtures

**Files:**
- Create: `scripts/make-fixtures.sh`, `src-tauri/tests/fixtures/audio/` (generated files), `src-tauri/tests/fixtures/README.md`, `src-tauri/tests/fixtures_present.rs`

**Interfaces:**
- Produces: `make-fixtures.sh` (bash, `set -euo pipefail`, takes the output folder as an argument, idempotent, uses only `ffmpeg`): 3-second 440 Hz tones as `tone-cbr.mp3` (128k), `tone-vbr.mp3` (VBR q4, 30 s long for seek tests), `tone.m4a` (AAC), `tone.flac`, `tone.ogg` (Vorbis), `tone.wav`, `tone-opus.ogg` (Opus, must be skipped), `tagged.mp3` (title "Example", artist "Example"), `junk-title.mp3` (title equals file stem, no artist), `cover.m4a` (embedded 64 px JPEG cover), `truncated.mp3` (first 10 KB of `tone-cbr.mp3`), `named/Example.mp3` (untagged copy, for parser and scanner tests). Each under 100 KB except `tone-vbr.mp3` (under 300 KB).
- `fixtures_present.rs`: every file above exists and `ffprobe`-independent size checks pass.

- [ ] **Step 1:** Write `tests/fixtures_present.rs`. Run `cargo test --test fixtures_present -- --test-threads=1`: FAIL.
- [ ] **Step 2:** Write `make-fixtures.sh`, run it with `scripts/make-fixtures.sh src-tauri/tests/fixtures/audio`, verify tags with `ffprobe` on `tagged.mp3` and `cover.m4a`.
- [ ] **Step 3:** Run the test: PASS. Run the script a second time: no file changes (`git status` clean after the first commit).
- [ ] **Step 4:** Commit `test: generated audio fixtures`.

### Task 7: README developer section

**Files:**
- Modify: `README.md` (add "Developing" with prerequisites, `pnpm dev`, `pnpm lint`, `pnpm lint:rust`, `pnpm types`, how to run one test file in each language, and the rule that the whole suite is never run at once, P10)

- [ ] **Step 1:** Write the section; check every command in it runs as written.
- [ ] **Step 2:** Update the README status table: spec 000 plan and tasks "done" once Tasks 1-6 are complete.
- [ ] **Step 3:** Commit `docs: developer commands`.

## Coverage

| AC | Task |
|---|---|
| AC-000-1 | 1, 5 |
| AC-000-2 | 2 |
| AC-000-3 | 3 |
| AC-000-4 | 1, every task's lint step |
| AC-000-5 | 3 |
| AC-000-6 | 4 |

FR-000-1 to FR-000-3: Tasks 1, 2, 5. FR-000-4, FR-000-5: Task 3. FR-000-6: Task 4. FR-000-7: Tasks 1, 7. FR-000-8: Task 1. FR-000-9: Task 1. FR-000-10: Task 1.
