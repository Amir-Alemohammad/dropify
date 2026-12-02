# Dropify

Dropify is a desktop music player for Ubuntu. Its library is the music the owner downloads from Telegram into `~/Downloads/Telegram Desktop`. It plays those files, cleans up their messy names, picks up new downloads on its own and works fully offline.

This repository holds the spec set (written first) and, later, the code (built second), using spec-driven development.

## How the spec set works

- `constitution.md` holds the principles every spec, plan and task must follow. Specs cite them by ID, for example `(P2)`.
- `glossary.md` defines the terms used across the specs.
- `decisions/` holds one ADR per decision (Status, Context, Decision, Consequences).
- `specs/<NNN>-<name>/` holds one feature each, flowing spec -> plan -> tasks:
  - `spec.md`: what and why (functional requirements `FR-NNN-n`, acceptance criteria `AC-NNN-n`).
  - `plan.md`: how it is built in this stack (Rust core + React UI).
  - `tasks.md`: an ordered checklist, each task tagged `[owner]` or `[assistant]`.
- Numbering: 000-099 are first-release features; 100+ are later features.
- `docs/design/` holds the design doc, the shared interfaces every plan builds on (`interfaces.md`: modules, types, commands, events, tests), and the clickable prototype (`prototype.html`, also published at https://claude.ai/artifact/2ff5zFQpxCoF5jXP6Rq8fS).
- `docs/open-questions.md` collects questions only the owner can answer; `docs/owner-answers.md` records the answers and where they were applied.
- `docs/release-checklist.md` is the list of checks before each release (spec 010).

Values marked "(proposed)" are the assistant's suggestions and wait for the owner to confirm them.

## Workflow

1. The owner reviews each `spec.md` and answers `docs/open-questions.md`.
2. Each spec has a `plan.md` and `tasks.md`; the owner reviews them with the spec. Shared names come from `docs/design/interfaces.md`.
3. Code is built task by task. A task is done when its acceptance criteria pass.
4. A spec changes before the code does: if the code needs to differ, the spec is updated first.

## Planned code layout

The code lives in this same folder once spec 000 is built (see `specs/000-project-setup/spec.md`):

```
dropify/
  src-tauri/   Rust core: library, tags, watcher, player, desktop integration
  src/         React + TypeScript interface
  specs/ decisions/ docs/   this spec set
```

## Developing

Prerequisites (Ubuntu 24.04):

- Node 23.6 or newer, pnpm 11.1.1 or newer, and the Rust toolchain pinned in `rust-toolchain.toml` (rustup installs it on first use).
- System packages: `sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev build-essential libasound2-dev`.
- Tools used by later specs and the fixture script: `sudo apt install playerctl pv inotify-tools ffmpeg`.
- Then run `pnpm install`.

Commands:

```
pnpm dev         # start the app (Vite dev server + Tauri window)
pnpm lint        # eslint, prettier check and tsc for the UI
pnpm lint:rust   # types:check, clippy (warnings are errors) and cargo fmt --check
pnpm types       # regenerate the shared TypeScript types in src/types/generated/
```

Run tests one file at a time. The whole suite is never run at once: this machine is memory-limited and a full or parallel run exhausts RAM (one test file at a time; never the whole suite). Cargo builds are capped at 4 jobs in `.cargo/config.toml`.

```
# one Rust test file (files are in src-tauri/tests/)
cargo test --manifest-path src-tauri/Cargo.toml --test app_paths -- --test-threads=1

# one UI test file
pnpm vitest run src/layout/__tests__/AppShell.test.tsx --no-file-parallelism
```

Audio fixtures for the Rust tests live in `src-tauri/tests/fixtures/audio/` and are committed. To regenerate them (needs ffmpeg), delete the files you want rebuilt and run `scripts/make-fixtures.sh src-tauri/tests/fixtures/audio`. Existing files are skipped.

Where the app writes while running:

- Logs: `~/.local/state/dropify/dropify.YYYY-MM-DD.log`
- Settings: `~/.config/dropify/settings.toml`

## Status

| Spec | Title | Release | spec.md | plan.md | tasks.md |
|---|---|---|---|---|---|
| `000-project-setup` | Project setup | first | ready for review | done | done |
| `001-design-system` | Design system | first | ready for review | ready for review | ready for review |
| `002-library-scan` | Library scan and database | first | ready for review | ready for review | ready for review |
| `003-names-and-tags` | Track names and tags | first | ready for review | ready for review | ready for review |
| `004-folder-watcher` | Folder watcher | first | ready for review | ready for review | ready for review |
| `005-playback-engine` | Playback engine | first | ready for review | ready for review | ready for review |
| `006-library-views-and-search` | Library views and search | first | ready for review | ready for review | ready for review |
| `007-playlists-and-likes` | Playlists and likes | first | ready for review | ready for review | ready for review |
| `008-now-playing-and-queue` | Now playing bar and queue | first | ready for review | ready for review | ready for review |
| `009-desktop-integration` | Ubuntu desktop integration | first | ready for review | ready for review | ready for review |
| `010-packaging-and-release` | Packaging and release | first | ready for review | ready for review | ready for review |
