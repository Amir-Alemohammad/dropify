# Dropify

Dropify is a music player for Ubuntu, made for songs you download with Telegram Desktop. It reads the music in your Telegram download folder, cleans up the messy file names, and picks up new downloads on its own.

- **Your files stay as they are.** Dropify reads the folder and never moves, renames or deletes your music. Your edits to titles and artists are stored in its own database; it writes tags into a file only if you turn on "Also save into the file" in the tag editor.
- **No network, no account.** The app makes no network requests and has no sign-in.

<p align="center">
  <img src="docs/images/main-window-dark.png" alt="Dropify main window in the dark theme: library sidebar, All tracks list with New and Needs tags badges, and the player bar" width="900">
</p>

<p align="center"><sub>The main window in the dark theme, from the design prototype. Track names are invented examples.</sub></p>

## Features

- Library scan of the watched folder, kept in step with the disk; removed files are marked missing, never deleted.
- Titles and artists from file tags first, then a cleaner for messy Telegram names, then your own edits in the tag editor.
- New downloads appear by themselves, grouped and announced, and are marked "New".
- Playback with queue, shuffle, repeat, seek and volume, remembered between sessions.
- Views for all tracks, recently added, artists, liked and needs tags; sortable columns; search that works for English and Persian.
- Likes and named playlists that can be renamed, reordered and deleted.
- Player bar and queue drawer along the bottom of the window.
- Ubuntu integration: media keys, sound menu and lock screen controls, tray icon, close to background, single instance, download notifications, and no sleep while playing.
- Dark and light themes, bundled fonts with Persian glyphs, and an interface that adapts to narrow windows.

## Install

Download the latest release from the Releases page of this repository (Ubuntu 24.04, 64-bit).

- **.deb (recommended):** `sudo apt install ./Dropify_0.1.0_amd64.deb`
- **AppImage:** `chmod +x Dropify_0.1.0_amd64.AppImage && ./Dropify_0.1.0_amd64.AppImage`

Remove the .deb with `sudo apt remove dropify`.

## Your data

Dropify keeps its own data in these folders (your music files are touched only by the opt-in tag write described above):

- Settings: `~/.config/dropify/settings.toml`
- Library database and cover cache: `~/.local/share/dropify/` and `~/.cache/dropify/`
- Logs: `~/.local/state/dropify/`

To remove everything Dropify stored, delete those folders. Settings > About shows the exact paths on your machine.

## Build from source

Prerequisites (Ubuntu 24.04):

- The Rust toolchain pinned in `rust-toolchain.toml` (rustup installs it on first use).
- Node 23.6 or newer and pnpm 11.1.1 or newer.
- Tauri's Linux system packages: `sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev build-essential libasound2-dev`.
- Optional, for the fixture script and later checks: `sudo apt install playerctl pv inotify-tools ffmpeg`.

```
pnpm install
pnpm tauri dev      # run the app with hot reload
pnpm tauri build    # build the .deb and AppImage in src-tauri/target/release/bundle/
```

## How the project is built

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

Values marked "(proposed)" are suggestions that wait for the owner to confirm them.

## Workflow

1. The owner reviews each `spec.md` and answers `docs/open-questions.md`.
2. Each spec has a `plan.md` and `tasks.md`; the owner reviews them with the spec. Shared names come from `docs/design/interfaces.md`.
3. Code is built task by task. A task is done when its acceptance criteria pass.
4. A spec changes before the code does: if the code needs to differ, the spec is updated first.

## Development

Commands:

```
pnpm dev         # start the app (Vite dev server + Tauri window)
pnpm lint        # eslint, prettier check and tsc for the UI
pnpm lint:rust   # types:check, clippy (warnings are errors) and cargo fmt --check
pnpm types       # regenerate the shared TypeScript types in src/types/generated/
```

Run tests one file at a time. The whole suite is never run at once: this machine is memory-limited and a full or parallel run exhausts RAM (one test file at a time; never the whole suite). Cargo builds are capped at 2 jobs in `.cargo/config.toml`.

```
# one Rust test file (files are in src-tauri/tests/)
cargo test --manifest-path src-tauri/Cargo.toml --test app_paths -- --test-threads=1

# one UI test file
pnpm vitest run src/layout/__tests__/AppShell.test.tsx --no-file-parallelism
```

Audio fixtures for the Rust tests live in `src-tauri/tests/fixtures/audio/` and are committed. To regenerate them (needs ffmpeg), delete the files you want rebuilt and run `scripts/make-fixtures.sh src-tauri/tests/fixtures/audio`. Existing files are skipped.

## License

Dropify is released under the [MIT License](LICENSE). Third-party libraries and fonts keep their own licenses, listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); the .deb installs both files in `/usr/share/doc/dropify/`.

## Project status

| Spec | Title | Release | spec.md | plan.md | tasks.md |
|---|---|---|---|---|---|
| `000-project-setup` | Project setup | first | ready for review | done | done |
| `001-design-system` | Design system | first | ready for review | done | done |
| `002-library-scan` | Library scan and database | first | done | done | done |
| `003-names-and-tags` | Track names and tags | first | done | done | done |
| `004-folder-watcher` | Folder watcher | first | done | done | done |
| `005-playback-engine` | Playback engine | first | done | done | done |
| `006-library-views-and-search` | Library views and search | first | done | done | done |
| `007-playlists-and-likes` | Playlists and likes | first | done | done | done |
| `008-now-playing-and-queue` | Now playing bar and queue | first | done | done | done |
| `009-desktop-integration` | Ubuntu desktop integration | first | done | done | done |
| `010-packaging-and-release` | Packaging and release | first | in progress | in progress | in progress |
