# Spec 006 Library Views and Search: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner. Depends on specs 000-003 (shell, tokens, `list_tracks`, tag editor), 005 (`play_context`, `play_next`, `enqueue`) and 007 (playlists, likes) for the playlist and Liked views.

- [ ] [assistant] Task 1: `TextNormalizer` in Rust and TypeScript with shared cases (FR-006-10; AC-006-2, AC-006-3)
- [ ] [assistant] Task 2: Library store, `ViewFilter`, `TrackSorter`, `ArtistGrouper` (FR-006-8, FR-006-11, FR-006-12, FR-006-13; AC-006-1, AC-006-4)
- [ ] [assistant] Task 3: `TrackSearch` and the 2,000-track performance test (FR-006-9; AC-006-2, AC-006-3, AC-006-7)
- [ ] [assistant] Task 4: `TracksView`, `ArtistsView`, `TrackList` (virtualised above 2,000), `TrackRow`, `ViewHeader`, sidebar views (FR-006-1 to FR-006-5, FR-006-14, FR-006-16, FR-006-18; AC-006-1, AC-006-5)
- [ ] [assistant] Task 5: Context menu, multi-select, Properties, Show in folder, keyboard shortcuts (FR-006-6, FR-006-7, FR-006-15; AC-006-6)
- [ ] [assistant] Task 6: Sort per view, last view and scroll restore through settings (FR-006-8, FR-006-17; AC-006-4, AC-006-8)

## Owner review

- [ ] [owner] Review the mixed Persian and English screenshot in `review/` against the prototype (P6, P8)
- [ ] [owner] Try searching a few songs by Persian and English words in the dev app (AC-006-2, AC-006-3)
- [ ] [owner] Confirm "Recently added" covers 30 days (proposed)
- [ ] [owner] Confirm featured artists stay inside titles for now (proposed)
- [ ] [owner] Confirm the Most played sort option (proposed)
