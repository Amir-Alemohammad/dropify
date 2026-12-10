# Spec 004 Folder Watcher: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner. Depends on specs 000, 002, 003 and the decoder probe from spec 005; the notifier and window focus from spec 009 are used through traits until 009 lands.

- [x] [owner] Check `inotify-tools` and `pv` are installed (done in spec 000 tasks)
- [x] [assistant] Task 1: Observe Telegram Desktop's download naming with `inotifywait`, read-only, while the owner downloads one song (FR-004-3)
- [x] [assistant] Task 2: `DownloadSettler` (FR-004-2, FR-004-3; AC-004-1)
- [x] [assistant] Task 3: `FolderWatcher` with health and polling fallback (FR-004-1, FR-004-4, FR-004-8, FR-004-9, FR-004-10; AC-004-1, AC-004-3)
- [x] [assistant] Task 4: `NewTrackAnnouncer` and the "New" rule (FR-004-5, FR-004-6, FR-004-7; AC-004-4, AC-004-6)
- [x] [assistant] Task 5: UI messages, folder box status, playback isolation check (FR-004-6, FR-004-8, FR-004-10; AC-004-1, AC-004-3, AC-004-4, AC-004-5, AC-004-6)
- [x] [owner] Task 6: Download one real song in Telegram Desktop with Dropify open (AC-004-2)

## Owner review

- [x] [owner] Confirm the "New" badge rule: until played or 7 days, whichever comes first (proposed)
- [x] [owner] Confirm new downloads are not added to the current queue automatically (proposed)
- [x] [owner] Confirm the toast and notification wording of FR-004-6
- [x] [owner] Review Task 1's note on Telegram's temporary names

## Notes

- Owner review items: the proposed answers were shown to the owner on 2026-12-10 (badge until played or 7 days; no automatic queueing; FR-004-6 wording; Task 1 note) and kept, since the owner asked for no change.
- Task 1 (2026-12-10): Telegram Desktop writes straight into the final file name, with no temporary name; see [notes/telegram-download-naming.md](notes/telegram-download-naming.md). A file is listed once it has been closed, its size is stable for 3 seconds and it decodes (R91).
- Owner-guided check, part 1 (2026-12-10, test folder, isolated data folders): pass for AC-004-1 (a slow 5 MB copy was not listed while copying and was listed 4 seconds after it ended, with the message), AC-004-4 (three files at once gave one grouped message), AC-004-3 (a deleted file was hidden within 5 seconds) and the folder-removed case (the missing-folder screen, playback kept going, recovery by itself after 28 seconds). Found: no "New" badge in a first-ever session; fixed (R103).
- Owner-guided check, part 2 (2026-12-10, the real Telegram folder read-only, isolated data folders): two real downloads were never listed. Cause: their ID3 tag (a lyrics frame with a bad text marker) made the decoder lock onto a false frame inside the tag, so the files could neither be probed nor played. Fixed by skipping leading ID3v2 tags before decoding, and a complete download is now listed even if it does not decode (R104). After the fix, AC-004-2 and AC-004-6 pass: each real download was listed once with the "New" badge and the message, the badge survived a restart, and playing the song removed it.
- AC-004-5 (no gap or queue change while files come and go) was observed during part 1 with music playing; it was not measured beyond listening.
- Owner request during the session (R105): volume and mute must survive closing the app and a system shutdown; saved about 1 second after each change.
