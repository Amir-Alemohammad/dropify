# Release checklist

Run from top to bottom for every release (spec 010, FR-010-7). Tests run one file at a time (P10): never run a whole suite in one command.

## 1. Version

- [ ] `pnpm version:set <version>`
- [ ] `pnpm version:check` exits 0 (package.json, Cargo.toml, Cargo.lock and tauri.conf.json agree)
- [ ] `CHANGELOG.md` has a section for the version listing changes by spec number

## 2. Lint

- [ ] `pnpm lint`
- [ ] `pnpm check:bundle` (bundle targets, dependencies, desktop entry, icon sizes)
- [ ] `cargo fmt --check` (in `src-tauri/`)
- [ ] `cargo clippy -- -D warnings` (in `src-tauri/`)

## 3. Tests, one file per command

- [ ] Each Rust test file: `cargo test --test <name> -- --test-threads=1`, one after another, for every file in `src-tauri/tests/` (list them with `ls src-tauri/tests/*.rs`)
- [ ] Each UI test file: `pnpm vitest run <file> --no-file-parallelism`, one after another
- [ ] Record any skipped file and why

## 4. Build

- [ ] `pnpm tauri build`
- [ ] `src-tauri/target/release/bundle/deb/dropify_<version>_amd64.deb` exists
- [ ] `src-tauri/target/release/bundle/appimage/dropify_<version>_amd64.AppImage` exists
- [ ] `dpkg -I` on the `.deb` shows only the expected dependencies (no GStreamer codec packages)

## 5. Install and acceptance

- [ ] Owner: `sudo apt install ./src-tauri/target/release/bundle/deb/dropify_<version>_amd64.deb`
- [ ] Dropify is in the app grid with its icon and plays the library
- [ ] Acceptance criteria of every spec changed in this release pass in the installed app
- [ ] Right-click an MP3 in Files, Open With Dropify plays it

## 6. Memory (P4)

- [ ] Play the owner's library with the window open for 10 minutes, then `scripts/measure-memory.sh window-open`: under 300 MB PSS (total of Dropify and its WebKit child processes)
- [ ] Close the window, keep playing for 10 minutes, then `scripts/measure-memory.sh window-closed`: under 140 MB PSS (AC-005-9; P4 target raised 2026-12-10)
- [ ] Each run appends a line to `docs/memory-log.md`; copy both numbers into the `Memory:` line of the version's section of `CHANGELOG.md`

## 6a. Spec 009 desktop checks on the installed build

Run on the installed `.deb` (R117), where the dock and desktop entry are real. The owner installs `playerctl` first (`sudo apt install playerctl`).

- [ ] Close while playing, reopen from the dock (AC-009-4): music keeps playing with the window closed (`playerctl -p dropify status` prints `Playing`), then click the dock icon and the window returns with the same state
- [ ] Hidden-window memory (AC-005-9) is the `window-closed` measurement in section 6
- [ ] Second launch (AC-009-5): with Dropify running, run `dropify` in a terminal, then `pgrep -c -x dropify` prints `1` after a second and the existing window comes to the front (clicking the dock icon only raises the window and does not test this)
- [ ] Ctrl+Q in the window quits at once, and `pgrep -x dropify` prints nothing afterwards
- [ ] Lock screen (AC-009-3): lock while playing, the lock screen shows the title and artist, and `playerctl -p dropify metadata` lists the same
- [ ] New-download notification with the window closed (FR-004-7, FR-009-8): copy a song into the watched folder, a desktop notification appears and the song is marked New when the window opens
- [ ] Suspend inhibit while playing (AC-009-7): `gdbus call --session --dest org.gnome.SessionManager --object-path /org/gnome/SessionManager --method org.gnome.SessionManager.IsInhibited 4` prints `(true,)` while playing and `(false,)` after pausing
- [ ] Volume and mute persistence (R105, R106): set a volume, mute, reboot, and both are restored on launch

## 7. Upgrade and uninstall (when a previous version is installed)

- [ ] Installing over the previous version keeps likes, playlists, title and artist fixes, and settings
- [ ] `sudo apt remove dropify` leaves `~/.local/share/dropify/`, `~/.config/dropify/` and `~/.cache/dropify/` in place

## 8. Publish to the private repository

- [ ] Commit `chore(release): <version>`
- [ ] `git tag v<version>` and `git push --follow-tags`
- [ ] The repository stays private (FR-010-12). Before making anything public: check the name "Dropify" for conflicts and list all licenses in About (FR-010-11)
