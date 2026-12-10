# Spec 006: Library views and search

## Summary

This spec defines the main window's views (All tracks, Recently added, Artists, one artist, Liked, Needs tags, and each playlist from spec 007), the track list's columns and row actions, sorting, and search that works for both English and Persian text (P6). The layout follows the prototype (P8).

## Release

First release.

## Users and scenarios

- **Find a song fast:** the owner types "namdar" and sees every Rad Namdar track, including ones where the name came only from the file name.
- **Persian search:** the owner types a Persian word with an Arabic "ي" and still finds the title written with a Persian "ی".
- **Browse an artist:** the owner opens Artists, picks Sara Vahdat and plays all of his tracks.
- **Clean up:** the owner opens "Needs tags" and fixes names one by one (spec 003).

## Functional requirements

- FR-006-1: Sidebar views, in this order, each with a count: All tracks, Recently added, Artists, Liked, Needs tags (count in the warning color when above 0). Then the Playlists section (spec 007). Then the folder box (spec 002 and 004).
- FR-006-2: Each track view has a header with: a small label (for example "Library", "Artist", "Playlist"), the view title, and "N tracks · total time" (for example "68 tracks · 5 h 12 min"). Buttons: Play (plays the view in order from the first track) and Shuffle.
- FR-006-3: Track list columns: #, cover, title (with badges, and the raw file name in small grey type under it), artist (clicking it opens the artist), date added, duration, and actions (like heart, ⋯ menu). The narrow layout follows spec 001, FR-001-8.
- FR-006-4: Badges in the title cell: "New" (spec 004), "Needs tags" (spec 003), and an error icon for a track that failed to play (spec 005).
- FR-006-5: Clicking a row plays it within the view's context (spec 005, FR-005-3). Clicking the playing row pauses or resumes. The playing row shows animated equalizer bars and the accent color.
- FR-006-6: The ⋯ menu has: Play next, Add to queue, Edit title & artist, Add to playlist (with the list of playlists and "New playlist…"), Remove from this playlist (in a playlist view only), Show in folder (opens the file manager with the file selected), and Properties (format, bitrate, size, path, tag source).
- FR-006-7: Right-clicking a row opens the same menu. Selecting several rows with Ctrl or Shift and opening the menu applies Play next, Add to queue and Add to playlist to all of them (proposed).
- FR-006-8: Sort options for library views: Recently added (default), Title A-Z, Artist A-Z, Longest first, Most played (proposed). Clicking a column header sorts by it. The choice is remembered per view. Playlists keep their own order (spec 007).
- FR-006-9: Search matches the display title, display artist, album and raw file name. It filters the current view as the owner types, with no Enter key needed, within 50 ms for 2,000 tracks (proposed).
- FR-006-10: Search and sort comparisons normalize text the same way: lower case; Arabic `ي` and `ك` equal Persian `ی` and `ک`; `ۀ` equals `ه` (R83, via NFKD to U+06D5, mapped to `ه`); Arabic-Indic and Persian digits equal 0-9; the zero-width non-joiner, `_` and `-` equal a space; diacritics and tatweel are ignored; repeated spaces collapse.
- FR-006-11: The Artists view is a grid of round artist covers (spec 001, FR-001-9) with name and track count, sorted by track count then name, plus a line saying how many tracks have no artist. Search filters artists by name.
- FR-006-12: Artists with names differing only in case or by the normalization in FR-006-10 are shown as one artist (proposed). Featured artists inside titles are not split out in the first release.
- FR-006-13: "Recently added" lists tracks first seen in the last 30 days (proposed), newest first.
- FR-006-14: Empty states (from the prototype): no liked tracks, no tracks need tags, empty playlist, nothing matches the search, and no new files. Each says what will appear there and how.
- FR-006-15: Keyboard: Space toggles play when focus is not in a text field; Ctrl+F focuses search; Enter on a focused row plays it; the ⋯ menu opens with the context-menu key or Shift+F10; Esc closes menus and dialogs.
- FR-006-16: The list scrolls smoothly with 2,000 tracks. Above that, it switches to a virtualised list (ADR-0003).
- FR-006-17: The last open view and scroll position are restored on start.
- FR-006-18: The interface (menus, buttons, messages) is in English in the first release; Persian track, artist and playlist names are fully supported (owner, 2026-12-02). A Persian interface is a later spec (`docs/later-ideas.md`, 100).

## Acceptance criteria

- AC-006-1: The sidebar counts match the database: All tracks 68 on the owner's folder, and Needs tags equals the number of tracks with no display title or artist.
- AC-006-2: Searching `namdar` lists every track whose display artist or raw file name contains "Namdar".
- AC-006-3: A test track titled with Persian `ی` is found by a query typed with Arabic `ي`, and a title with a zero-width non-joiner is found by a query with a plain space.
- AC-006-4: Each sort option orders the list as named, and the choice is kept after switching views and back.
- AC-006-5: Clicking an artist name in a row opens that artist's view; Play there plays only that artist's tracks.
- AC-006-6: "Show in folder" opens the file manager with the file selected.
- AC-006-7: With a generated test library of 2,000 tracks, typing in search updates the list in under 50 ms per keystroke and scrolling shows no visible stutter.
- AC-006-8: Restarting the app returns to the last view.

## Open questions

- Should featured artists ("feat. Nima Roo") also appear under that artist? (proposed: later)
- Is 30 days right for "Recently added"?
