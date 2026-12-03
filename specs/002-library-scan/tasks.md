# Spec 002 Library Scan and Database: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner.

Build order with spec 003: Tasks 1-5 here, then spec 003 Tasks 1-4, then Tasks 6-8 here.

## Build

- [ ] [assistant] Task 1: Database and Migrator with 0001_init (FR-002-12)
- [ ] [assistant] Task 2: FolderWalker (AC-002-5)
- [ ] [assistant] Task 3: Fingerprinter (AC-002-4)
- [ ] [assistant] Task 4: TrackRepository and TrackMapper (FR-002-7, FR-002-10)
- [ ] [assistant] Task 5: LibraryScanner (AC-002-2, AC-002-3, AC-002-4, AC-002-8, FR-002-9)
- [ ] [assistant] Task 6: LibraryService, commands and events (AC-002-2, AC-002-6)
- [ ] [assistant] Task 7: UI library store, folder box and Choose folder screen (AC-002-6, FR-002-11)
- [ ] [assistant] Task 8: Checks on the real folder, read-only (AC-002-1, AC-002-2, AC-002-6; AC-002-7 after spec 005)

## Review

- [ ] [owner] Open Dropify and see all 68 songs and the folder box counts (AC-002-1)
- [ ] [owner] Confirm or change: subfolders 2 levels deep, missing tracks kept 90 days (spec 002 open questions)

## Notes

- Real-folder check results (filled in by Task 8):
  - AC-002-1: pass with a corrected expectation. The app (isolated XDG data/config/cache dirs, fresh DB) indexed 68 tracks; the folder box shows 58 MP3 and 10 M4A, not 56/12. A read-only `ls` of the folder confirms 58 .mp3 and 10 .m4a files, so the expected 56/12 was wrong, not the scan. 0 tracks missing.
  - AC-002-2: pass. After a restart the track rows were byte-identical to the first run (diff of `select * from tracks`), 0 marked missing, and a manual Rescan toast said "No new files". The window was blank in the first capture, so "tracks appear before the scan finishes" was not observed directly; unit tests cover that order.
  - AC-002-6: pass. A nonexistent `watched_folder` showed "Your music folder is missing" with Choose folder. The native picker was driven with xdotool (ctrl+L, typed path, Enter), settings.toml changed to the fixture copy folder, and the scan indexed it (3 tracks). Fixture files under 100 KiB are skipped (MIN_AUDIO_BYTES), so tone-vbr.mp3 copies were used. Setting restored in the temp config.
  - AC-002-7: deferred to spec 005 Task 4.
  - Details: .superpowers/sdd/plan/s002-task-8-report.md
