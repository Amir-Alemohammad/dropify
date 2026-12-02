# Spec 004: Folder watcher

## Summary

When the owner downloads a song in Telegram Desktop, it should appear in Dropify by itself. This spec defines how the core watches the folder (`notify`), waits until a download has finished before reading it, and how new tracks are announced and marked "New".

## Release

First release.

## Users and scenarios

- **Download while Dropify is open:** the owner taps download on a song in Telegram; a few seconds after it finishes, the song appears at the top of "Recently added" with a "New" badge, and a small message says so.
- **Download while Dropify is closed:** the song is picked up by the start-up scan (spec 002) and is marked "New" the same way.
- **Telegram deletes or re-downloads a file:** the track is hidden or updated without a restart.

## Functional requirements

- FR-004-1: The core watches the watched folder with `notify` (inotify on Linux) for create, modify, rename and remove events, through `notify-debouncer-full` to merge bursts of events.
- FR-004-2: A new or changed file is processed only once it has settled: its size has not changed for 3 seconds (proposed) and it can be opened and decoded (spec 005's decoder probe). Until then it is not listed. If it never settles within 10 minutes (proposed), it is ignored until the next event.
- FR-004-3: Files Telegram Desktop uses while downloading (temporary names, if any) are ignored by extension and by the settle rule. The exact temporary file behaviour of Telegram Desktop is checked during planning (open question).
- FR-004-4: A removed file is marked missing (spec 002, FR-002-6). A renamed file inside the folder keeps its identity by fingerprint.
- FR-004-5: Tracks are "New" when `first_seen_at` is after the previous app session's last scan. The "New" badge stays until the owner plays the track or until 7 days pass (proposed).
- FR-004-6: For each new track, the UI shows a short message: "New from Telegram: <title> — <artist>", or "New from Telegram: <raw file name> · needs a name" when it needs tags. Several new tracks within 10 seconds are grouped: "3 new tracks from Telegram".
- FR-004-7: A desktop notification for new tracks (spec 009) is shown only when the window is closed or not focused, and only if enabled in settings (on by default, owner 2026-12-02).
- FR-004-8: The sidebar's folder box shows a green pulsing dot and "Watching folder" while the watcher runs. If watching fails (folder removed, inotify limit reached), it shows "Not watching" in the warning color with the reason and a "Retry" button.
- FR-004-9: If the inotify watch limit is reached, the message says how to raise it (`fs.inotify.max_user_watches`) and Dropify falls back to a rescan every 60 seconds (proposed).
- FR-004-10: Watching never interrupts playback, and adding a new track never changes what is playing or the queue order.

## Acceptance criteria

- AC-004-1: Copying a 5 MB test MP3 into the watched folder with a slow copy (for example `pv -L 500k`) does not list it while copying, and lists it within 5 seconds after the copy ends, with a "New" badge and the message from FR-004-6.
- AC-004-2: Downloading a real song in Telegram Desktop while Dropify is open lists it after the download finishes, once, not twice.
- AC-004-3: Deleting the test file hides the track within 5 seconds.
- AC-004-4: Copying 3 test files at once shows one grouped message, "3 new tracks from Telegram".
- AC-004-5: With music playing, adding and removing files causes no gap in the audio and no change to the queue.
- AC-004-6: Playing a "New" track removes its badge.

## Open questions

- Does Telegram Desktop write into the final file name while downloading, or into a temporary file it renames at the end? (to check while planning)
- Should new downloads be added to the end of the current queue automatically? (proposed: no)
- How long should the "New" badge stay: until played, 7 days, or both (proposed both)?
