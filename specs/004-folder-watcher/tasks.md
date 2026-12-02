# Spec 004 Folder Watcher: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner. Depends on specs 000, 002, 003 and the decoder probe from spec 005; the notifier and window focus from spec 009 are used through traits until 009 lands.

- [ ] [owner] Check `inotify-tools` and `pv` are installed (done in spec 000 tasks)
- [ ] [assistant] Task 1: Observe Telegram Desktop's download naming with `inotifywait`, read-only, while the owner downloads one song (FR-004-3)
- [ ] [assistant] Task 2: `DownloadSettler` (FR-004-2, FR-004-3; AC-004-1)
- [ ] [assistant] Task 3: `FolderWatcher` with health and polling fallback (FR-004-1, FR-004-4, FR-004-8, FR-004-9, FR-004-10; AC-004-1, AC-004-3)
- [ ] [assistant] Task 4: `NewTrackAnnouncer` and the "New" rule (FR-004-5, FR-004-6, FR-004-7; AC-004-4, AC-004-6)
- [ ] [assistant] Task 5: UI messages, folder box status, playback isolation check (FR-004-6, FR-004-8, FR-004-10; AC-004-1, AC-004-3, AC-004-4, AC-004-5, AC-004-6)
- [ ] [owner] Task 6: Download one real song in Telegram Desktop with Dropify open (AC-004-2)

## Owner review

- [ ] [owner] Confirm the "New" badge rule: until played or 7 days, whichever comes first (proposed)
- [ ] [owner] Confirm new downloads are not added to the current queue automatically (proposed)
- [ ] [owner] Confirm the toast and notification wording of FR-004-6
- [ ] [owner] Review Task 1's note on Telegram's temporary names
