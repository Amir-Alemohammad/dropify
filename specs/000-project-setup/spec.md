# Spec 000: Project setup

## Summary

This spec sets up the code base: a Tauri 2 app with a Rust core and a React + TypeScript UI (ADR-0002, ADR-0003), the folder structure that keeps the code clean (P9), the shared command and event contract between core and UI, logging, and the developer commands for running, checking and testing one file at a time (P10).

## Release

First release. Every other spec builds on it.

## Users and scenarios

- **Owner as developer:** clones or opens `~/Projects/dropify`, runs one command and sees the empty Dropify window with the prototype's shell layout.
- **Assistant building a feature:** knows where each new class, type and constant goes without asking.

## Functional requirements

- FR-000-1: The repository root is `~/Projects/dropify`. The Tauri app lives in the root: `src-tauri/` for Rust and `src/` for the UI. The spec set (`specs/`, `decisions/`, `docs/`) stays beside them.
- FR-000-2: The Rust core is organised by feature module, each with one responsibility (P9):

  ```
  src-tauri/src/
    main.rs              starts the app only
    app/                 AppState, setup and wiring of services
    commands/            thin Tauri command handlers, one file per feature
    events/              event names and the EventEmitter wrapper
    library/             LibraryRepository (queries), LibraryScanner, TrackMapper
    metadata/            TagReader, TagWriter, NameParser
    watcher/             FolderWatcher, DownloadSettler
    player/              PlayerService, Queue, AudioOutput, ShuffleOrder
    playlists/           PlaylistRepository, LikeRepository
    desktop/             MprisBridge, Tray (if approved), Notifier
    settings/            SettingsStore
    db/                  Database (connection), migrations/
    types/               shared structs and enums (Track, PlayerState, ...)
    constants/           paths, limits, supported extensions
    errors/              AppError and conversions
  ```
- FR-000-3: The UI is organised the same way:

  ```
  src/
    main.tsx  App.tsx
    components/          reusable pieces (TrackRow, Cover, Menu, Dialog, Toast)
    views/               AllTracks, Recent, Artists, Artist, Liked, NeedsTags, Playlist
    layout/              Sidebar, Header, PlayerBar, QueueDrawer
    services/            PlayerService, LibraryService, PlaylistService (classes wrapping invoke/listen)
    state/               stores that hold core state for React
    types/               TypeScript types mirroring the core's types
    constants/           routes, sort options, labels
    styles/              tokens.css (spec 001), base.css, component CSS
    utils/               formatting (time, dates), one helper per file
  ```
- FR-000-4: Types sent between core and UI are defined once in Rust (`types/`) and generated into TypeScript (`src/types/generated/`) with `ts-rs` (proposed), so the two sides cannot drift.
- FR-000-5: Every Tauri command returns `Result<T, AppError>`. `AppError` has a stable `code` and a plain-English `message` the UI can show.
- FR-000-6: The core logs with `tracing` to `$XDG_STATE_HOME/dropify/dropify.YYYY-MM-DD.log` (default `~/.local/state/dropify/dropify.YYYY-MM-DD.log`), rotated daily, 7 files kept (proposed). Logs never contain more than file names and paths inside the watched folder.
- FR-000-7: Developer commands (in `package.json` scripts and documented in `README.md`):
  - `pnpm tauri dev`: run the app with hot reload.
  - `pnpm lint`: ESLint + Prettier check for the UI; `cargo clippy -- -D warnings` and `cargo fmt --check` for the core.
  - `pnpm vitest run <file> --no-file-parallelism` and `cargo test --test <name> -- --test-threads=1`: run one test file. No script runs the whole suite (P10).
- FR-000-8: Rust edition 2021 (or newer if stable), pinned in `rust-toolchain.toml`. Node and pnpm versions are pinned in `package.json` (`engines`, `packageManager`).
- FR-000-9: `.gitignore` excludes `node_modules/`, `dist/`, `src-tauri/target/` and any local database or log files.
- FR-000-10: The window opens at 1200 x 760 px, minimum 400 x 600 px, titled "Dropify", with the system title bar (proposed; a custom title bar is a later option).

## Content and data

### Main crates and packages (proposed versions are pinned in plan.md)

| Purpose | Rust crate | UI package |
|---|---|---|
| App shell | `tauri` 2 | `@tauri-apps/api` 2 |
| Tags | `lofty` | — |
| Decoding and output | `symphonia`, `rodio` | — |
| Folder watching | `notify`, `notify-debouncer-full` | — |
| Database | `rusqlite` (bundled) | — |
| Desktop media controls | `mpris-server` | — |
| Type sharing | `ts-rs` | — |
| Logging | `tracing`, `tracing-appender` | — |
| Errors | `thiserror` | — |
| UI | — | `react`, `react-dom`, `vite`, `typescript` |
| Tests | built-in `cargo test` | `vitest` |

## Acceptance criteria

- AC-000-1: `pnpm tauri dev` opens a window titled "Dropify" showing the empty shell (sidebar, header, player bar) from spec 001.
- AC-000-2: The folders in FR-000-2 and FR-000-3 exist, and `main.rs` contains only startup code.
- AC-000-3: Changing a field of a shared Rust type and running the type generator changes the matching file in `src/types/generated/`.
- AC-000-4: `cargo clippy -- -D warnings`, `cargo fmt --check` and `pnpm lint` all pass on the empty project.
- AC-000-5: A sample command `app_version` returns the version from `Cargo.toml`, and the UI shows it in the settings or about area.
- AC-000-6: After the app starts, `~/.local/state/dropify/dropify.YYYY-MM-DD.log` contains a start line with the version.

## Open questions

- Is `app.dropify.Dropify` acceptable as the app ID? (proposed)
- System title bar or a custom one matching the prototype? (proposed: system title bar first)
