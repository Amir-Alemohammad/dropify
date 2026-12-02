# Spec 007: Playlists and likes

## Summary

This spec defines likes (a heart on any track, collected in the Liked view) and playlists (named, ordered lists the owner builds), stored in the library database (ADR-0006) and kept even when a file goes missing for a while (spec 002).

## Release

First release.

## Users and scenarios

- **Quick favourite:** while a song plays, the owner taps the heart in the player bar; it appears in Liked.
- **Build a mix:** the owner creates "Late night drive", adds tracks from several views with the ⋯ menu, then drags them into order.
- **Re-download:** a liked file is deleted and later downloaded again from Telegram; it comes back liked and in its playlists (spec 002, fingerprint).

## Functional requirements

- FR-007-1: Every track row and the player bar have a heart button. Clicking toggles the like at once. Liked view lists liked tracks, most recently liked first (sortable like other views).
- FR-007-2: Playlists are created with the "+" button in the sidebar's Playlists section or with "New playlist…" in a track's "Add to playlist" menu. The name field appears inline (no system dialog), with Create and Esc to cancel. Names are 1-80 characters, any language, shown with `dir="auto"`.
- FR-007-3: Two playlists can have the same name (proposed: allowed, as names are just labels).
- FR-007-4: Adding a track already in the playlist asks inline: "Already in <playlist>. Add again?" with Add and Skip (proposed). Adding several tracks skips duplicates and says how many were added.
- FR-007-5: In a playlist view, tracks can be reordered by drag and drop, and with Alt+Up and Alt+Down on a focused row. The order is saved at once.
- FR-007-6: Playlist header actions: Play, Shuffle, Rename, Delete. Delete asks for confirmation inside the page ("Delete <name>? Tracks stay in your library."). Deleting a playlist never deletes music (P2).
- FR-007-7: Playlists in the sidebar can be reordered by drag and drop.
- FR-007-8: Missing tracks stay in playlists but are hidden and skipped; they return when the file returns.
- FR-007-9: Playlist export and import (`.m3u8`) are not in the first release (owner, 2026-12-02); see `docs/later-ideas.md`.

## Acceptance criteria

- AC-007-1: Liking a track from the player bar shows it at the top of Liked, and the heart is filled in every place the track appears.
- AC-007-2: Creating "Late night drive" and adding 4 tracks from different views lists them in the order added; dragging the 4th to the top keeps that order after a restart.
- AC-007-3: Renaming a playlist to a Persian name shows it right-to-left in the sidebar and header.
- AC-007-4: Deleting a playlist asks for confirmation, removes it, and all its tracks are still in All tracks.
- AC-007-5: A liked test file moved out of the folder and back is still liked and in its playlists.

## Open questions

- Allow duplicate tracks in one playlist? (proposed: allowed after asking)
- Smart playlists (for example "Most played this month") later? (proposed: later spec)
