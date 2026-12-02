# Dropify design

Date: 2026-12-02. Status: approved direction, specs ready for owner review.

## Intent

The owner downloads music from Telegram with Telegram Desktop. The files pile up in `~/Downloads/Telegram Desktop` (68 audio files on 2026-12-02: 56 MP3, 12 M4A), many with names that are numbers, message IDs, YouTube IDs or channel handles. The owner wants a pleasant, Spotify-like music player on Ubuntu that turns that folder into a proper library without any extra steps: download in Telegram, and the song is in Dropify.

## Goals

- Play every song in the Telegram downloads folder, MP3 and M4A, on a stock Ubuntu 24.04.
- Show clean titles and artists, from tags first, then from a name parser, with an easy editor for the rest.
- Pick up new downloads on its own and mark them "New".
- Library views (all, recent, artists, liked, needs tags), search that handles Persian, playlists, likes and a queue.
- Behave like a real Ubuntu app: media keys, the GNOME sound menu, playing in the background.
- Stay light on memory.

## Non-goals (first release)

- No Telegram login or API, no streaming from chats (ADR-0001).
- No online lookups: cover art, lyrics, artist info (P3).
- No Windows, macOS or other Linux desktops as targets (P11).
- No Persian-language interface yet (track names in Persian are fully supported).
- No equalizer, crossfade, ReplayGain or gapless playback.
- No mobile app or sync between devices.

## Anti-goals

These would make Dropify a failure even if it worked:
- Moving, renaming or deleting the owner's music files, or damaging a file when writing tags (P2).
- Guessing names silently so wrong names look like facts (P7).
- Using as much memory as a browser (P4).
- Breaking Persian text (letters disconnected, wrong direction) (P6).

## Constraints

- Ubuntu 24.04 LTS, GNOME, x86_64; Rust 1.98, Node 23 and pnpm already installed.
- No GStreamer AAC decoder on the machine, so the WebView cannot play M4A (ADR-0004).
- Memory-limited machine: tests run one file at a time (P10).
- The owner's clean-code rules (P9).

## Approaches considered

| Approach | Trade-off | Outcome |
|---|---|---|
| Tauri 2: Rust core + React UI | Small and light; prototype design carries over; audio must be done in Rust | **Chosen** (owner, 2026-12-02) |
| Electron + TypeScript | Easiest; reliable codecs in Chromium; 150 MB+ idle memory | Rejected (P4) |
| GTK4 + libadwaita (Python or Rust) | Native look, light; prototype must be redone; GStreamer lacks AAC here | Rejected |

Music source options (local folder only; folder + Telegram account; Telegram account only): the owner chose local folder only (ADR-0001).

## Decided by the owner

- Local folder only (ADR-0001).
- Clickable prototype as the design reference (`docs/design/prototype.html`, P8).
- Rust core with Tauri (ADR-0002).
- Name: Dropify (ADR-0007).
- Spec-driven development in `~/Projects/dropify`, same layout as the Belvorio project.

- Owner answers of 2026-12-02 (`docs/owner-answers.md`): tag edits saved in Dropify, written into the file only when asked (ADR-0005); MP3, M4A, FLAC, OGG and WAV; keep playing when the window closes; restore the last track paused; English interface first; private GitHub repository; new-download notifications and a tray icon; keep the saffron accent.

## Proposed by the assistant (owner to confirm)

The remaining values marked "(proposed)" in the specs, collected in `docs/open-questions.md`.

## Architecture

```
React UI (src/)                         Rust core (src-tauri/)
  views, layout, components   invoke     commands/  -> services
  services/ (PlayerService,  -------->     LibraryScanner, LibraryRepository, TrackMapper
    LibraryService, ...)                   TagReader, TagWriter, NameParser
  state/ (stores)            <--------     FolderWatcher, DownloadSettler
                               events      PlayerService (symphonia + rodio), Queue
                                           MprisBridge, Notifier, SettingsStore
                                           Database (SQLite, migrations)
```

The core owns all state (P5). The UI is a view of it and can be destroyed while music plays (spec 009).

## Feature map

| Spec | Feature |
|---|---|
| 000 | Project setup, folder layout, shared types, tooling |
| 001 | Design system from the prototype |
| 002 | Library scan and SQLite database |
| 003 | Track names, tags, name parser, tag editor |
| 004 | Folder watcher for new downloads |
| 005 | Playback engine in Rust |
| 006 | Library views and search |
| 007 | Playlists and likes |
| 008 | Player bar and queue drawer |
| 009 | Ubuntu desktop integration (MPRIS, background, settings) |
| 010 | Packaging and release |

Later ideas (100+) are listed in `docs/later-ideas.md`.

## Build order (proposed)

1. 000, 001: the empty app with the real look.
2. 002, 003: the library appears with clean names.
3. 005, 008: it plays.
4. 006, 007: views, search, playlists, likes.
5. 004: new downloads appear on their own.
6. 009, 010: desktop integration, then the `.deb`.

Each step ends with a working app the owner can try.

## Left to the builder

Exact crate versions, the database schema details beyond spec 002's table list, the internal threading model of the player, and UI component structure within the folders of spec 000. These are written in each spec's `plan.md`.
