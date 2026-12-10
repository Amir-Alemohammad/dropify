# Spec 005 Playback Engine: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner. Depends on specs 000 and 002 (database, `TrackRepository`) and on the audio fixtures from spec 000's `scripts/make-fixtures.sh`.

- [ ] [assistant] Task 1: `TrackDecoder`: streaming symphonia source, probe, accurate seek (FR-005-8, FR-005-17; AC-005-6, AC-005-7, AC-005-8)
- [ ] [assistant] Task 2: `PlayQueue` and `ShuffleOrder` (FR-005-3 to FR-005-7, FR-005-13; AC-005-1 to AC-005-5)
- [ ] [assistant] Task 3: `AudioEngine` thread, `AudioOutput` trait, volume curve (FR-005-9, FR-005-10, FR-005-11, FR-005-14; AC-005-11)
- [ ] [assistant] Task 4: `PlayerService`, player commands and events, `PlayHistory`, migration `0003_plays` (FR-005-1, FR-005-2, FR-005-10, FR-005-11, FR-005-12, FR-005-13, FR-005-15; AC-005-8)
- [ ] [assistant] Task 5: `PlayerStateStore`, migration `0004_player_state` (FR-005-16; AC-005-10)
- [x] [assistant] Task 6: Decode check of real and fixture files (AC-005-7), reduced scope per R68; the UI, memory, restore and unplug checks moved to spec 008 (see its plan, "Carry-forward from spec 005")

## Owner review

- [ ] [owner] Listen to all 12 `.m4a` files and a few MP3s in the dev app: no clicks, no gaps longer than a blink between tracks (AC-005-7, FR-005-9)
- [ ] [owner] Confirm pause when headphones are unplugged (proposed)
- [ ] [owner] Confirm true gapless and crossfade stay out of the first release (proposed)
- [ ] [owner] Check the error message wording for a damaged file (FR-005-12)

## Notes

### AC-005-7 decode results (2026-12-09)

Tool: `cargo run --example decode_check -- <paths>` (`src-tauri/examples/decode_check.rs`). It opens each file read-only with `TrackDecoder`, decodes it fully with no audio output, and exits non-zero on any failure. Durations are probed (container) and decoded (sample count).

Fixtures, `src-tauri/tests/fixtures/audio/`: 13 files, 11 OK, 2 expected failures.

| File | Probed | Decoded | Rate | Ch | Result |
|---|---|---|---|---|---|
| cover.m4a | 3023 ms | 3041 ms | 44100 | 1 | OK |
| junk-title.mp3 | 3000 ms | 3000 ms | 44100 | 1 | OK |
| named/1779036482_Kavian - Lantern.mp3 | 3000 ms | 3000 ms | 44100 | 1 | OK |
| tagged.mp3 | 3000 ms | 3000 ms | 44100 | 1 | OK |
| tone-cbr.mp3 | 3000 ms | 3000 ms | 44100 | 1 | OK |
| tone-opus.ogg | - | - | - | - | unsupported_codec (expected) |
| tone-vbr-noxing.mp3 | 5067 ms | 5067 ms | 22050 | 1 | OK |
| tone-vbr.mp3 | 150000 ms | 150000 ms | 22050 | 1 | OK |
| tone.flac | 3000 ms | 3000 ms | 44100 | 1 | OK |
| tone.m4a | 3023 ms | 3041 ms | 44100 | 1 | OK |
| tone.ogg | 3000 ms | 3000 ms | 44100 | 1 | OK |
| tone.wav | 3000 ms | 3000 ms | 8000 | 1 | OK |
| truncated.mp3 | 3000 ms | 575 ms | 44100 | 1 | decode_failed (expected) |

The `.m4a` files in `~/Downloads/Telegram Desktop` (read only): 13 found, not 10 as R68 expected. 13 OK, 0 failed; probed and decoded durations match to the millisecond. All are 44100 Hz stereo.

| File | Duration | Result |
|---|---|---|
| 01. Old Harbor, Kavian - SIREN11 (feat. Kavian) | 155480 ms | OK |
| Sara_Vahdat_Shabgard_Official_Video | 465327 ms | OK |
| Old Harbor - Dock Rap (Official Music Video) | 169900 ms | OK |
| Bokon Boland (Nima Kamran x Melodist) | 224002 ms | OK |
| Delam Gerefte | 428106 ms | OK |
| BOULEVARD | 161309 ms | OK |
| Mosafer | 145426 ms | OK |
| Falcon | 181487 ms | OK |
| RAD_NAMDAR_x_STONE_K4_x_YAS_ARMAN_Shield (Official Visualizer) | 433957 ms | OK |
| Rad_Namdar_Gole_Sorkh (OFFICIAL TRACK) | 207029 ms | OK |
| Rad_Namdar_Sepideh_feat_Rowan (OFFICIAL TRACK) | 338059 ms | OK |
| Shabe Roshan | 372262 ms | OK |
| Darya - Parvaz I Official Audio | 160055 ms | OK |

Deferred to spec 008 by R68: AC-005-1 to AC-005-5 via the UI, AC-005-9, AC-005-10, AC-005-11, AC-002-7, and the audible check.
