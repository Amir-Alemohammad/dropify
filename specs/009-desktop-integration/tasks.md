# Spec 009 Ubuntu Desktop Integration: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner.

- [x] [assistant] Task 1: Settings fields and settings screen (FR-009-10)
- [x] [assistant] Task 2: MPRIS bridge (FR-009-1, FR-009-2; AC-009-1, AC-009-2, AC-009-3)
- [x] [assistant] Task 3: Tray icon with playback menu (FR-009-7; AC-009-6)
- [x] [assistant] Task 4: Close to background, recreate window, single instance, quit (FR-009-3 to FR-009-6, FR-009-9; AC-009-4, AC-009-5)
- [x] [assistant] Task 5: New-download notifications and suspend inhibit (FR-009-8, FR-009-12; AC-009-7)
- [ ] [owner] Check on your desktop: keyboard media keys, the sound menu and lock screen show Dropify, the tray icon works, closing the window keeps music playing (AC-009-2, AC-009-3, AC-009-4, AC-009-6)
- [x] [owner] Answer: now-playing notifications on track change? (proposed: off). Inhibit suspend while playing? (proposed: yes)

## Notes

- FR-009-11: start at login is not in the first release (owner, 2026-12-02); later idea 113.
- Owner answers (2026-12-10): the proposed defaults were kept (now-playing notifications off; inhibit suspend while playing on), since the owner asked for no change.
- Owner-guided check (2026-12-10, real Telegram folder read-only, isolated data folders): the owner reported everything working for the tray icon in the top bar and its menu (Play/Pause label, Next, Show, Quit), the settings screen, turning the tray icon off and on, keyboard media keys, and the GNOME sound menu (AC-009-2, AC-009-3 sound menu part, AC-009-6). Found and fixed during the session: turning the tray icon off and on could not re-register it (same indicator id; now a fresh id per install).
- Not checked by the owner before the merge (asked to merge): closing the window while playing and reopening it, with the hidden-window memory measurement (AC-009-4, AC-005-9), a second launch (AC-009-5), Ctrl+Q, the lock screen, new-download notifications with the window closed, and suspend inhibit (AC-009-7). The final whole-branch review of spec 009 was not run either.
- Logo: the owner chose the drawn "Drop Note" mark on 2026-12-10 (app icon, tray icon, sidebar); see specs/001-design-system.
