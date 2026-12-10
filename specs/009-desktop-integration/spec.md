# Spec 009: Ubuntu desktop integration

## Summary

This spec makes Dropify behave like a proper Ubuntu app: media keys and the GNOME sound menu through MPRIS, music that keeps playing with the window closed (P5), a launcher entry, a single running instance, optional desktop notifications for new downloads, and settings.

## Release

First release.

## Users and scenarios

- **Keyboard media keys:** the owner presses Play/Pause on the keyboard while in another app; Dropify pauses.
- **Top bar:** the GNOME sound menu shows Dropify with the cover, title and controls; the lock screen shows the same.
- **Close the window:** music keeps playing; clicking Dropify in the dock brings the window back.
- **Quit:** Quit in the menu or Ctrl+Q stops music and exits.

## Functional requirements

- FR-009-1: The core publishes an MPRIS 2 player on D-Bus as `org.mpris.MediaPlayer2.dropify` with `mpris-server`. It supports PlayPause, Play, Pause, Next, Previous, Seek, SetPosition, Volume, Shuffle and LoopStatus, and reports Metadata (title, artist, album, length, cover as a `file://` URL to the cached cover, spec 003) and PlaybackStatus.
- FR-009-2: Media keys and the GNOME sound menu work through MPRIS only (no global key grabs).
- FR-009-3: Closing the window while music plays hides the window and keeps the core running (owner, 2026-12-02). Closing it while nothing plays quits. A setting "Keep playing when the window is closed" (on by default) controls this.
- FR-009-4: While hidden, the UI's WebView is destroyed to save memory and recreated when the window is shown again (P4), restoring the view and scroll position.
- FR-009-5: Showing the window again: clicking the dock icon, running `dropify` again, or "Raise" from the GNOME sound menu (MPRIS Raise).
- FR-009-6: Only one Dropify runs at a time. Starting it again shows the existing window (Tauri single-instance plugin).
- FR-009-7: A tray icon in the top bar with Play/Pause, Next, Show and Quit, on by default (owner, 2026-12-02), with a setting to hide it. Ubuntu 24.04 shows it through its built-in AppIndicator extension. Clicking the icon shows or hides the window.
- FR-009-8: Desktop notifications for new downloads (spec 004, FR-004-7, on by default, owner 2026-12-02) and for "Now playing" on track change (proposed: off) use the freedesktop notification service, with a setting for each.
- FR-009-9: Ctrl+Q and a Quit item in the app menu always quit, saving player state (spec 005, FR-005-16).
- FR-009-10: Settings screen (opened with a gear button in the sidebar, or Ctrl+,): watched folder (spec 002), theme (spec 001), keep playing when closed, notifications for new downloads, now-playing notifications, tray icon, and an About section with the version and open-source licenses.
- FR-009-11: Start at login is not in the first release (owner, 2026-12-02); see `docs/later-ideas.md`.
- FR-009-12: Dropify inhibits system suspend while playing (through the freedesktop `org.freedesktop.login1` inhibitor or GNOME session inhibit) and releases it when paused (proposed).

## Acceptance criteria

- AC-009-1: `playerctl -p dropify metadata` shows the current title, artist and length; `playerctl -p dropify play-pause` toggles playback.
- AC-009-2: The keyboard's Play/Pause, Next and Previous keys control Dropify while another app has focus.
- AC-009-3: The GNOME sound menu and lock screen show Dropify's cover, title, artist and working buttons.
- AC-009-4: Closing the window while music plays keeps it playing; the dock icon reopens the window on the same view. Memory while hidden is under 140 MB PSS (P4, raised from 80 MB on 2026-12-10) (P4).
- AC-009-5: Starting `dropify` a second time focuses the first window and starts no second process.
- AC-009-6: The tray icon shows in the top bar; its Play/Pause, Next, Show and Quit items work, and turning the setting off removes the icon.
- AC-009-7: The system does not suspend from inactivity while music plays, and does when paused.

## Open questions

- Now-playing notifications on track change? (proposed: off)
- Inhibit suspend while playing? (proposed: yes)
