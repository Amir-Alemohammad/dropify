# Spec 005: Playback engine

## Summary

This spec defines how the Rust core plays audio (ADR-0004): decoding with `symphonia`, output with `rodio`, the play queue, shuffle and repeat, seeking, volume, what happens at the end of a track, and how playback state is reported to the UI and remembered between sessions. The player bar and queue drawer that display this state are spec 008.

## Release

First release.

## Users and scenarios

- **Play an album-like run:** the owner clicks a track in "All tracks"; the rest of the list plays after it.
- **Shuffle an artist:** the owner opens Rad Namdar and taps Shuffle; every one of the artist's tracks plays once in random order.
- **Background listening:** the owner closes the window; music continues, and media keys still work (spec 009).
- **Next day:** the owner reopens Dropify; the last track is loaded at the same position, paused.

## Functional requirements

- FR-005-1: The `PlayerService` in the core is the only owner of playback state (P5): current track, position, playing or paused, volume, muted, shuffle, repeat mode, the context and up next.
- FR-005-2: Commands from the UI: `play_context(context, start_track_id)`, `toggle_play`, `play`, `pause`, `next`, `previous`, `seek(ms)`, `set_volume(0-100)`, `toggle_mute`, `set_shuffle(bool)`, `cycle_repeat`, `play_next(track_id)`, `enqueue(track_id)`, `remove_from_up_next(index)`, `move_in_up_next(from, to)`, `clear_up_next`, `jump_to(queue_index)`.
- FR-005-3: A context is the list the track was started from (all tracks in the current sort, an artist, a playlist, search results, Needs tags, Recently added, Liked). It is saved as a list of track IDs when playback starts, so later changes to the view do not change what plays next.
- FR-005-4: Order of play: the current track, then up next (in the order the owner added them; "Play next" puts the track first), then the rest of the context.
- FR-005-5: Shuffle builds a random order of the remaining context once, with each track once (no repeats until all have played). Turning shuffle off continues in the original order from the current track.
- FR-005-6: Repeat modes cycle Off, All, One. Off: stop after the last track. All: start the context again (reshuffled if shuffle is on). One: replay the current track; pressing Next still moves on.
- FR-005-7: Previous goes to the start of the current track if more than 3 seconds have played, otherwise to the previous track.
- FR-005-8: Seeking is accurate to within 0.5 seconds for MP3 and M4A, including variable-bitrate MP3.
- FR-005-9: Tracks follow each other without a gap longer than 50 ms (proposed). True gapless playback (no silence at all) is a later option.
- FR-005-10: Volume is 0-100 on a perceptual (logarithmic) curve. The volume and mute state are saved.
- FR-005-11: The core sends a `player:state` event when anything other than position changes, and a `player:position` event 4 times a second (proposed) while playing. The UI never polls.
- FR-005-12: If a track fails to decode (damaged file, unsupported codec), the player shows "Couldn't play <title>: <short reason>", marks the track with an error icon, and moves to the next track. Three failures in a row stop playback.
- FR-005-13: If a track's file goes missing while playing, the current track plays to the end if already buffered, then is skipped.
- FR-005-14: If the audio device changes (headphones unplugged, Bluetooth disconnects), playback pauses (proposed) and resumes on the default output when the owner presses Play.
- FR-005-15: Every play is recorded in the `plays` table with whether it reached at least 50% (proposed), for later "Most played" views.
- FR-005-16: On quit, the player saves the current track, position, context, up next, shuffle, repeat and volume. On the next start, it restores them paused; it never autoplays on start (owner, 2026-12-02).
- FR-005-17: Memory: the player decodes in a streaming way and does not load whole files into memory (P4). Long files (for example the 24 MB, about 25-minute files in the folder) use no more memory than short ones.

## Acceptance criteria

- AC-005-1: Clicking the 5th track in "All tracks" plays it, and Next plays the 6th.
- AC-005-2: "Play next" on track A and "Add to queue" on tracks B and C, while another track plays, plays A, then B, then C, then the context continues.
- AC-005-3: With shuffle on in an artist with 4 tracks, 4 Next presses play each track once, then stop with repeat Off.
- AC-005-4: Repeat One replays the current track at its end; Next still moves on.
- AC-005-5: Previous at 0:10 restarts the track; Previous at 0:02 goes to the previous track.
- AC-005-6: Seeking to 2:00 in a variable-bitrate test MP3 shows and plays 2:00 within 0.5 seconds.
- AC-005-7: A test FLAC, OGG Vorbis and WAV file each play, and all 12 `.m4a` files from the owner's folder play on this machine without installing any codec package.
- AC-005-8: A damaged test file (truncated to 10 KB) shows the error message and the next track starts.
- AC-005-9: Closing the window keeps the music playing; the app's memory is then under 140 MB PSS (P4; raised from 80 MB by the owner on 2026-12-10), measured with `scripts/measure-memory.sh` (spec 010).
- AC-005-10: Quitting at 1:23 in a track and restarting shows that track at 1:23, paused, with the same queue.
- AC-005-11: Unplugging headphones pauses playback.

## Open questions

- Should playback pause or continue on the speakers when headphones are unplugged? (proposed: pause)
- Is true gapless playback needed for the first release? (proposed: no)
- Add a crossfade or volume normalization (ReplayGain)? (proposed: later spec)
