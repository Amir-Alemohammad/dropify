# Spec 007 Playlists and Likes: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner.

- [x] [assistant] Task 1: Migration 0004 and LikeRepository (FR-007-1, FR-007-8)
- [x] [assistant] Task 2: PlaylistRepository and PlaylistService (FR-007-2 to FR-007-8; AC-007-4, AC-007-5 at service level)
- [x] [assistant] Task 3: Commands, Liked view and playlist store (AC-007-1)
- [x] [assistant] Task 4: Sidebar playlists, inline create, Add to playlist menu (FR-007-2, FR-007-4, FR-007-7)
- [x] [assistant] Task 5: Playlist view actions, reordering and delete (AC-007-2, AC-007-3, AC-007-4, AC-007-5)
- [x] [owner] Try it on your library: like a few songs, build a playlist with a Persian name, reorder it, restart Dropify (AC-007-1 to AC-007-3)
- [x] [owner] Answer: allow the same track twice in a playlist after asking? (proposed: yes)

## Notes

- FR-007-9: playlist export and import are not in the first release (owner, 2026-12-02); later idea 114.
- Owner-guided check session, 2026-12-10 (ruling R88), app run with isolated data folders; the real Telegram folder was only read (95 tracks). The owner reported every check as working:
  - Likes: heart on rows and in the player bar, Liked view newest first, unlike removes the track (AC-007-1).
  - Playlists: create with a Persian name, Add to playlist (single, multi with count, duplicate prompt, New playlist… from the menu), row reorder by grip and Alt+Up/Down, sidebar reorder, rename, Remove from this playlist, Play and Shuffle from the header, delete with confirm keeping tracks in the library (AC-007-2, AC-007-4, AC-007-5).
  - Duplicates: allowed after asking, as proposed.
  - Spec 006 leftovers: Properties now sits above the sticky header; search feels instant.
  - Not checked in the app: persistence after a restart (AC-007-3, covered by repository tests) and the spec 003 tag-edit retry on test files.
  - The final whole-branch review of spec 007 was not run before the owner asked to merge.
