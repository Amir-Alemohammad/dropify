# Release checklist

Run from top to bottom for every release (spec 010, FR-010-7). Tests run one file at a time (P10): never run a whole suite in one command.

## 1. Version

- [ ] `node scripts/set-version.mjs <version>`
- [ ] `node scripts/set-version.mjs --check` exits 0
- [ ] `CHANGELOG.md` has a section for the version listing changes by spec number

## 2. Lint

- [ ] `pnpm lint`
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

- [ ] Play the owner's library with the window open for 10 minutes, then `scripts/measure-memory.sh window-open`: under 300 MB PSS
- [ ] Close the window, keep playing for 10 minutes, then `scripts/measure-memory.sh window-closed`: under 80 MB PSS
- [ ] Copy both numbers into the version's section of `CHANGELOG.md`

## 7. Upgrade and uninstall (when a previous version is installed)

- [ ] Installing over the previous version keeps likes, playlists, title and artist fixes, and settings
- [ ] `sudo apt remove dropify` leaves `~/.local/share/dropify/`, `~/.config/dropify/` and `~/.cache/dropify/` in place

## 8. Publish to the private repository

- [ ] Commit `chore(release): <version>`
- [ ] `git tag v<version>` and `git push --follow-tags`
- [ ] The repository stays private (FR-010-12). Before making anything public: check the name "Dropify" for conflicts and list all licenses in About (FR-010-11)
