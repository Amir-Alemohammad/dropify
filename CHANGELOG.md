# Changelog

## 0.1.2 (2026-12-11)

- A song played from search results now has a next song: the other matches play first, then the rest of the list. Before, a search with one match stopped after that song.
- Clicking the song that is already playing or paused now also moves it into the list you clicked in, without restarting it. A play list kept from an earlier search or session no longer leaves Next with nothing to play.

## 0.1.1 (2026-12-11)

- The window keeps its size, position and maximized state after it is closed, after quitting and after a restart.
- Clearer settings icon: a toothed gear instead of a sun-like shape.

## 0.1.0 (2026-12-10)

Memory: installed 0.1.0 while playing, PSS over the process tree: window closed 128 MB after settling (target under 140 MB, P4 as raised on 2026-12-10); window open 320 MB measured 17 s after reopening the window (target under 300 MB; the 10-minute measurement is still to do)

### Spec 000: Project setup

- Tauri 2 app with a Rust core and a React + TypeScript UI, a shared command and event contract, logging, and one-file test commands.

### Spec 001: Design system

- Dark and light themes, bundled fonts with Persian glyphs, icons and an app shell that adapts to narrow windows.
- New "Drop Note" logo for the app icon, tray icon and sidebar.

### Spec 002: Library scan

- Finds music in the watched folder, keeps a library database in step with the disk, and marks removed files missing without deleting anything.

### Spec 003: Names and tags

- Titles and artists come from file tags first, then a cleaner for messy Telegram file names, then your own edits in the tag editor.
- Tag edits are written from the displayed values, and the window title follows library changes.

### Spec 004: Folder watcher

- New downloads appear by themselves after they finish, are grouped and announced, and are marked "New".
- Files whose ID3 tag has an invalid lyrics frame are no longer skipped, and complete undecodable downloads are listed.

### Spec 005: Playback engine

- Decoding and output in the core with queue, shuffle, repeat, seek and volume, remembered between sessions.
- Volume and mute are saved soon after they change, also with no track loaded.

### Spec 006: Library views and search

- Views for all tracks, recently added, artists, liked and needs tags, with sortable columns and search that works for English and Persian.
- The window remembers sort, last view and scroll position.

### Spec 007: Playlists and likes

- Heart any track, build named playlists, rename, delete and reorder them; both survive a file going missing for a while.

### Spec 008: Now playing bar and queue

- Player bar along the bottom and a queue drawer, both showing the core's playback state.

### Spec 009: Ubuntu desktop integration

- Media keys, sound menu and lock screen controls, a tray icon with a playback menu, close to background, single instance, new-download notifications and suspend inhibit while playing.

### Spec 010: Packaging and release

- `.deb` and AppImage bundles for Ubuntu 24.04 with a desktop entry that opens audio files, a version sync script, a memory measurement script and a release checklist.
- Quitting never waits on D-Bus, and the last interface changes before closing are kept.
