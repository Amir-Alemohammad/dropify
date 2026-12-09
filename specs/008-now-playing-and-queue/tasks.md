# Spec 008 Now Playing Bar and Queue: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner.

- [x] [assistant] Task 1: Player bar layout and now-playing part (FR-008-1, FR-008-2; AC-008-1, AC-008-3)
- [x] [assistant] Task 2: Seek bar with drag-then-seek (FR-008-3; AC-008-2)
- [x] [assistant] Task 3: Volume slider and player shortcuts (FR-008-4; AC-008-6)
- [x] [assistant] Task 4: Queue drawer (FR-008-5 to FR-008-7; AC-008-4, AC-008-5)
- [x] [assistant] Task 5: Window title and end-to-end check (FR-008-8; AC-008-1 to AC-008-6)
- [x] [owner] Play your library for a while: seek, skip, shuffle, repeat, add to queue and reorder up next (AC-008-2 to AC-008-5)
- [ ] [owner] Answer: big "Now playing" screen and mini player later? (proposed: later specs)

## Notes

- Owner-guided check session, 2026-12-09 (ruling R73), app run with isolated data folders, real Telegram folder read-only (93 tracks: 80 MP3, 13 M4A):
  - AC-008-1 to AC-008-6: pass. Bar shows cover, title and artist; window title follows the track; seek drag and click jump once; all transport buttons, shuffle and repeat (with the "1" marker) work; volume wheel, mute and unmute-on-change work; shortcuts work outside text fields; the queue drawer shows its three sections, pointer drag reorder works in the real WebKitGTK webview, remove and jump work, and the narrow overlay closes with Escape. Up next items were added through a dev-console `invoke('enqueue', ...)` because the track-row menu arrives in spec 006.
  - Spec 005 carry-forward: AC-005-1 to AC-005-5 pass through the bar; AC-005-10 pass (quit at 0:20 on a track, restart restored it paused at the same point); AC-005-11 pass (unplugging headphones pauses, Play resumes on the new device); the owner reports clean playback.
  - Moved: AC-005-9 to spec 009 (closing the window quits the app until WindowLifecycle exists, ruling R77); AC-002-7 and the real "Add to queue" menu to spec 006.
