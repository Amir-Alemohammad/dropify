# Spec 005 Playback Engine: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner. Depends on specs 000 and 002 (database, `TrackRepository`) and on the audio fixtures from spec 000's `scripts/make-fixtures.sh`.

- [ ] [assistant] Task 1: `TrackDecoder`: streaming symphonia source, probe, accurate seek (FR-005-8, FR-005-17; AC-005-6, AC-005-7, AC-005-8)
- [ ] [assistant] Task 2: `PlayQueue` and `ShuffleOrder` (FR-005-3 to FR-005-7, FR-005-13; AC-005-1 to AC-005-5)
- [ ] [assistant] Task 3: `AudioEngine` thread, `AudioOutput` trait, volume curve (FR-005-9, FR-005-10, FR-005-11, FR-005-14; AC-005-11)
- [ ] [assistant] Task 4: `PlayerService`, player commands and events, `PlayHistory`, migration `0003_plays` (FR-005-1, FR-005-2, FR-005-10, FR-005-11, FR-005-12, FR-005-13, FR-005-15; AC-005-8)
- [ ] [assistant] Task 5: `PlayerStateStore`, migration `0004_player_state` (FR-005-16; AC-005-10)
- [ ] [assistant] Task 6: Manual checks in the app and memory measurement (AC-005-1 to AC-005-5, AC-005-7, AC-005-9, AC-005-10, AC-005-11)

## Owner review

- [ ] [owner] Listen to all 12 `.m4a` files and a few MP3s in the dev app: no clicks, no gaps longer than a blink between tracks (AC-005-7, FR-005-9)
- [ ] [owner] Confirm pause when headphones are unplugged (proposed)
- [ ] [owner] Confirm true gapless and crossfade stay out of the first release (proposed)
- [ ] [owner] Check the error message wording for a damaged file (FR-005-12)
