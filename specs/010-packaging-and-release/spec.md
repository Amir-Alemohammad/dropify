# Spec 010: Packaging and release

## Summary

This spec defines how Dropify is built into an installable Ubuntu app, how versions are numbered, what checks pass before a release, and how memory use is verified (P4).

## Release

First release.

## Users and scenarios

- **Install:** the owner runs one command to build and installs the `.deb`; Dropify appears in the app grid with its icon.
- **Update:** a new version installs over the old one and keeps the library, likes, playlists and settings.

## Functional requirements

- FR-010-1: `pnpm tauri build` produces a `.deb` and an AppImage for x86_64 (P11).
- FR-010-2: The `.deb` installs the binary as `/usr/bin/dropify`, a `dropify.desktop` launcher (Name: Dropify; Categories: AudioVideo;Audio;Player; MimeType for MP3, M4A, FLAC, OGG and WAV), and the icons from spec 001 in the hicolor theme.
- FR-010-3: Opening a supported audio file from the file manager with Dropify plays it within the context of its folder if the file is in the watched folder; otherwise it plays the file alone without adding it to the library (proposed).
- FR-010-4: The `.deb` lists only the system libraries Tauri needs on Ubuntu 24.04 (WebKitGTK 4.1 and its dependencies, ALSA). No GStreamer codec packages are needed (ADR-0004).
- FR-010-5: Versions follow semantic versioning, starting at `0.1.0`. The version lives in `src-tauri/Cargo.toml` and `package.json` and is kept in step by one script.
- FR-010-6: `CHANGELOG.md` records each version's changes by spec number.
- FR-010-7: Release checklist (in `docs/release-checklist.md`, written in this spec's plan): lint passes; each test file passes, run one at a time (P10); the acceptance criteria of changed specs pass in the built app; memory targets are measured (FR-010-8); the `.deb` installs and uninstalls cleanly.
- FR-010-8: Memory check: with the owner's 68-track library, measure memory as PSS over the app's process tree (P4) after 10 minutes playing with the window open, and after 10 minutes playing with the window closed. Targets are in P4.
- FR-010-9: Uninstalling the `.deb` leaves the library database, settings and caches in the home folder (normal Ubuntu behaviour). The About screen explains where they are, so the owner can remove them.
- FR-010-10: Auto-update is not in the first release (P3).
- FR-010-11: Before any public release (for example on GitHub or Flathub), the name "Dropify" is checked for existing apps and trademarks (ADR-0007), and every bundled font's and crate's license is listed in the About screen.
- FR-010-12: The source lives in a private GitHub repository on the owner's account, branch `main` (owner, 2026-12-02). Making it public later requires FR-010-11 first.

## Acceptance criteria

- AC-010-1: `pnpm tauri build` on the owner's machine produces `dropify_<version>_amd64.deb` and `dropify_<version>_amd64.AppImage`.
- AC-010-2: Installing the `.deb` with `sudo apt install ./dropify_<version>_amd64.deb` adds Dropify to the app grid with its icon, and it starts and plays all 68 tracks.
- AC-010-3: Installing version 0.1.1 over 0.1.0 keeps likes, playlists, overrides and settings.
- AC-010-4: Right-clicking an MP3 in Files and choosing "Open With Dropify" plays it.
- AC-010-5: The memory measurements from FR-010-8 are recorded in `CHANGELOG.md` for the release and meet P4.
- AC-010-6: `sudo apt remove dropify` removes the app and leaves `~/.local/share/dropify/` in place.

## Open questions

- `.deb` only, or also AppImage (proposed: both) or Flatpak later?
