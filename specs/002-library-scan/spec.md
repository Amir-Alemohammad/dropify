# Spec 002: Library scan and database

## Summary

This spec defines how Dropify finds music in the watched folder, what it stores about each track in the library database (ADR-0006), and how it keeps the database in step with the disk: new files are added, changed files are re-read, and removed files are marked missing, never deleted from disk (P2). Reading names and tags is spec 003; live watching is spec 004.

## Release

First release.

## Users and scenarios

- **First start:** the owner opens Dropify for the first time; it finds `~/Downloads/Telegram Desktop`, scans it and shows all 68 tracks within a few seconds.
- **Normal start:** the library shows at once from the database, then a background scan picks up anything that changed while the app was closed.
- **File removed in Telegram or the file manager:** the track disappears from lists, and its likes and playlist entries come back if the file returns.
- **Different folder:** the owner points Dropify at another folder in settings.

## Functional requirements

- FR-002-1: The watched folder defaults to `~/Downloads/Telegram Desktop`. If it does not exist, the first screen says so and offers "Choose folder…" (a native folder picker). The owner can change it in settings at any time; changing it starts a scan.
- FR-002-2: The scan reads the watched folder and its subfolders up to 2 levels deep (proposed). It skips hidden files and folders, symbolic links that point outside the folder, and files smaller than 100 KB (proposed, to skip voice notes and partial stubs).
- FR-002-3: Supported formats, by extension (case-insensitive): `.mp3`, `.m4a`, `.flac`, `.ogg` (Vorbis) and `.wav` (owner, 2026-12-02; all decoded by symphonia, ADR-0004). `.opus`, and `.ogg` files whose stream is Opus, are skipped until a later spec. Telegram voice notes are never included.
- FR-002-4: A track's identity is its path relative to the watched folder. The database also stores size, modified time and a fingerprint (size + hash of the first and last 64 KB, proposed) so a renamed or moved file inside the folder keeps its likes, playlist entries and overrides.
- FR-002-5: For each file, the scan compares size and modified time with the database. Unchanged files are skipped. New or changed files are passed to the tag reader (spec 003) and stored.
- FR-002-6: Files in the database but not on disk are marked `missing` with the time they went missing. Missing tracks are hidden from all views and from the queue. If a file with the same fingerprint appears again, the track is restored with its history.
- FR-002-7: Missing tracks older than 90 days are removed from the database (proposed). The music file is never touched.
- FR-002-8: The scan runs in a background thread. It never blocks playback or the UI. It sends progress events (files seen, files read) and a finished event with counts (added, updated, missing).
- FR-002-9: The first scan of 1,000 files finishes in under 20 seconds on the owner's machine (proposed); a repeat scan with no changes finishes in under 2 seconds.
- FR-002-10: Each track records `first_seen_at` (when Dropify first found it) and `file_modified_at`. "Recently added" and the "New" badge use `first_seen_at` (spec 004).
- FR-002-11: The sidebar's folder box shows the folder path, the number of tracks, the count per format, and the time of the last scan. A "Rescan" button runs a full scan and reports "No new files" or "N new files".
- FR-002-12: The library database schema is created and changed only by numbered migrations embedded in the binary, run at start inside a transaction. If a migration fails, the app shows an error and does not touch the database further.

## Content and data

### Tables (proposed)

| Table | Main columns |
|---|---|
| `tracks` | `id`, `rel_path`, `size`, `file_modified_at`, `fingerprint`, `format`, `duration_ms`, `bitrate`, `tag_title`, `tag_artist`, `tag_album`, `has_cover`, `guessed_title`, `guessed_artist`, `first_seen_at`, `missing_since` |
| `overrides` | `track_id`, `title`, `artist`, `written_to_file_at` |
| `likes` | `track_id`, `liked_at` |
| `playlists` | `id`, `name`, `created_at`, `position` |
| `playlist_items` | `playlist_id`, `track_id`, `position` |
| `plays` | `track_id`, `played_at`, `completed` |
| `scans` | `id`, `started_at`, `finished_at`, `added`, `updated`, `missing` |
| `schema_migrations` | `version`, `applied_at` |

The display name rule (override, then tags, then guessed name, then raw file name) is applied in the core's `TrackMapper`, not stored.

## Acceptance criteria

- AC-002-1: With an empty database and the 68-file folder, the first scan lists 68 tracks (58 MP3, 10 M4A) and the folder box shows those counts. The per-format counts follow the real folder: a read-only listing on 2026-12-03 found 58 `.mp3` and 10 `.m4a` files (the earlier 56/12 was a miscount; 002 tasks.md Notes).
- AC-002-2: Restarting the app shows the library before the background scan finishes, and the scan reports 0 added, 0 updated, 0 missing.
- AC-002-3: Moving a test file out of the folder and rescanning hides it; moving it back and rescanning restores it with its like and playlist entries.
- AC-002-4: Renaming a test file inside the folder and rescanning keeps its like (fingerprint match) and shows one track, not two.
- AC-002-5: A 50 KB `.mp3` file, a hidden `.x.mp3` file and a `.txt` file in the folder are not listed.
- AC-002-6: With the watched folder renamed away, the app shows the "Choose folder…" screen; choosing another folder scans it.
- AC-002-7: Starting a scan while a track plays causes no gap or stutter in the audio.
- AC-002-8: The test files used for AC-002-3 and AC-002-4 are copies in a separate test folder, not the owner's real files (P2).

## Open questions

- Scan subfolders 2 levels deep, or only the top folder? Telegram Desktop saves directly into the top folder by default.
- Keep missing tracks for 90 days, or another period?
- Should Dropify support more than one folder later (spec 1xx)?
