# Glossary

| Term | Meaning |
|---|---|
| Watched folder | The folder Dropify reads music from. Default `~/Downloads/Telegram Desktop`. |
| Track | One playable audio file in the watched folder, with its metadata. |
| Supported format | An audio file type Dropify plays: `.mp3`, `.m4a`, `.flac`, `.ogg` (Vorbis), `.wav` (spec 002). Opus comes later. |
| Tags | Metadata stored inside the audio file: ID3 for MP3, MP4 atoms for M4A. Title, artist, album, cover, duration. |
| Raw file name | The file name exactly as Telegram saved it, for example `1779036482_Kavian - Lantern.mp3`. |
| Guessed name | A title and artist that the name parser derived from the raw file name because the tags were empty (spec 003). |
| Override | A title or artist the owner typed in the tag editor. Stored in the library database, and written into the file only if the owner chooses (spec 003). |
| Display name | The title and artist shown in the interface: override first, then tags, then guessed name, then raw file name. |
| Needs tags | A track that has no title or no artist after all sources are tried. |
| New track | A track first seen after the previous scan or app start (spec 004). |
| Scan | A full pass over the watched folder that adds, updates and marks missing tracks (spec 002). |
| Missing track | A track in the database whose file is no longer on disk. Kept, hidden, and restored if the file comes back. |
| Library database | The SQLite file at `~/.local/share/dropify/library.db` (ADR-0006). |
| Context | The list a track was started from (all tracks, an artist, a playlist, search results). Playback continues through it. |
| Up next | Tracks the owner added with "Play next" or "Add to queue". They play before the rest of the context. |
| Queue | Now playing, then up next, then the rest of the context. |
| Core | The Rust part of the app (`src-tauri/`). Owns library, playback and settings (P5). |
| UI | The React + TypeScript part of the app (`src/`) shown in the window. |
| Command | A call from the UI to the core (Tauri `invoke`). |
| Event | A message from the core to the UI (Tauri `emit`), for example a playback position update. |
| MPRIS | The Linux standard for media players over D-Bus. It powers media keys and the GNOME sound menu (spec 009). |
