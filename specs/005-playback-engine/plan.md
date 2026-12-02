# Spec 005 Playback Engine: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The Rust core plays MP3, M4A, FLAC, OGG Vorbis and WAV with no system codecs, owns the queue (context + up next), shuffle, repeat, seek and volume, reports state and position to the UI by events, survives the window closing, handles bad files and device changes, records plays, and restores the last session paused.

**Architecture:** Three layers, each its own file and class (P9):
- `TrackDecoder` wraps a symphonia `FormatReader` + `Decoder` as a streaming `rodio::Source` (packets decoded on demand, no whole-file buffering, FR-005-17). It also offers `probe(&Path)` for spec 004 and accurate `seek(ms)` via symphonia's `SeekMode::Accurate`.
- `AudioEngine` runs on its own thread named `dropify-audio`. It owns the `rodio::OutputStream` and `Sink` (both `!Send`, which is why they live on one thread) and receives `EngineCommand` messages (`Load { path, start_ms }`, `Play`, `Pause`, `Seek(ms)`, `SetVolume(f32)`, `Stop`, `Shutdown`) over a `crossbeam-channel`. It sends back `EngineEvent` (`Position(ms)` every 250 ms while playing, `Finished`, `Error(String)`, `DeviceLost`). Device loss is detected when `cpal` reports a stream error; the engine pauses, drops the stream, and reopens on the default device on the next `Play` (FR-005-14). Gaps between tracks stay under 50 ms by pre-opening the next `TrackDecoder` when 2 s remain and appending it to the sink (FR-005-9).
- `PlayerService` is the facade the commands call. It holds `PlayerState`, `PlayQueue` and `ShuffleOrder` behind a `Mutex`, translates commands into `EngineCommand`s, consumes `EngineEvent`s on a small listener thread, and emits `player:state`, `player:position` (forwarded at 4 Hz, FR-005-11), `player:queue` and `player:error`. `PlayHistory` writes the `plays` table; `PlayerStateStore` saves and restores the session through the `player_state` table.

**Tech Stack:** Rust, `rodio` (with `default-features = false`, symphonia features for mp3, aac, isomp4, flac, vorbis, wav), `symphonia`, `cpal` (via rodio), `crossbeam-channel`, `rand` (shuffle), `rusqlite` (via `Database`). UI side is spec 008.

**Spec:** `specs/005-playback-engine/spec.md` (constitution P2, P4, P5, P10, P11; ADR-0004, ADR-0006). Contract: `docs/design/interfaces.md`.

## Global Constraints

- Only `PlayerService` mutates playback state (P5). Commands are thin and return the new `PlayerState` or `QueueSnapshot`.
- The `AudioEngine` thread is the only owner of rodio objects. No rodio type crosses a thread.
- Volume mapping 0-100 to amplitude is logarithmic: `amp = (10^(v/50) - 1) / 99` (0 → 0.0, 100 → 1.0); it lives in `player/volume_curve.rs` with a unit test.
- Constants in `constants/timing.rs` and `constants/limits.rs`: `POSITION_EVENT_INTERVAL = 250 ms`, `PREVIOUS_RESTART_THRESHOLD = 3 s`, `PRELOAD_BEFORE_END = 2 s`, `MAX_CONSECUTIVE_FAILURES = 3`, `COMPLETED_PLAY_RATIO = 0.5`.
- Migrations: `0003_plays.sql` (`plays(track_id, played_at, completed)`), `0004_player_state.sql` (single-row `player_state(current_track_id, position_ms, context_json, up_next_json, shuffle, repeat, volume, muted, saved_at)`).
- Tests use fixtures from `src-tauri/tests/fixtures/audio/` and a `NullAudioOutput` (a trait `AudioOutput` implemented by the real rodio output and by a fake that counts samples), so engine tests run without a sound card. Never the owner's real folder.
- Tests run one file at a time with `cargo test --test <name> -- --test-threads=1` (P10).

## Review Focus

1. **Thread safety:** no rodio or cpal object leaves the `dropify-audio` thread; `PlayerService` locks are never held while waiting on the engine channel (Task 3, Task 4).
2. **Queue order:** play next vs add to queue vs context, with shuffle on and off, and turning shuffle off mid-context (Task 2, AC-005-2, AC-005-3).
3. **Seek accuracy on VBR MP3** without a Xing header (Task 1, AC-005-6).
4. **Error path:** a truncated file shows an error and skips; three in a row stop (Task 4, AC-005-8).
5. **Memory:** streaming decode, nothing buffered per file beyond symphonia's packet buffer; under 80 MB PSS with the window closed (Task 6, AC-005-9).

---

### Task 1: TrackDecoder (streaming source, probe, accurate seek)

**Files:**
- Create: `src-tauri/src/player/track_decoder.rs`, `src-tauri/src/player/mod.rs`, `src-tauri/src/types/audio.rs` (`DecodedInfo { duration_ms, sample_rate, channels }` if not already in `types/`), `src-tauri/tests/track_decoder.rs`
- Modify: `src-tauri/Cargo.toml` (rodio, symphonia features)

**Interfaces:**
- Produces: `TrackDecoder::open(&Path) -> Result<TrackDecoder, AppError>`, `TrackDecoder::probe(&Path) -> Result<DecodedInfo, AppError>`, `impl rodio::Source for TrackDecoder`, `TrackDecoder::seek(ms) -> Result<u64, AppError>` (returns actual position).

- [ ] **Step 1:** Tests: every fixture format (MP3 CBR, MP3 VBR, M4A, FLAC, OGG Vorbis, WAV) opens and yields samples with the right duration ±50 ms (AC-005-7 logic); OGG Opus returns `AppError` code `unsupported_codec`; the truncated fixture returns `decode_failed` (AC-005-8 logic); seeking to 2.0 s in the VBR MP3 lands within 0.5 s (AC-005-6; the fixture for this test is 5 s long, generated by `scripts/make-fixtures.sh`).
- [ ] **Step 2:** Run `cargo test --test track_decoder -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement on symphonia `get_probe()`, `SeekMode::Accurate`, converting to `f32` interleaved samples.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(player): streaming symphonia decoder with accurate seek`.

### Task 2: PlayQueue and ShuffleOrder

**Files:**
- Create: `src-tauri/src/player/play_queue.rs`, `src-tauri/src/player/shuffle_order.rs`, `src-tauri/tests/play_queue.rs`

**Interfaces:**
- Consumes: `PlayContext`, `TrackId`, `RepeatMode`, `QueueSnapshot` (types).
- Produces: `PlayQueue::start(context, start_id)`, `next(auto: bool) -> Option<TrackId>`, `previous(position_ms) -> PreviousAction { Restart | Go(TrackId) }`, `play_next(ids)`, `enqueue(ids)`, `remove_up_next(i)`, `move_up_next(from, to)`, `clear_up_next()`, `jump_to(index)`, `set_shuffle(bool)`, `set_repeat(RepeatMode)`, `skip_missing(&HashSet<TrackId>)`, `snapshot(limit) -> QueueSnapshot`. `ShuffleOrder::new(ids, current, rng)` with a seeded RNG in tests.

- [ ] **Step 1:** Tests: start at index 4, next gives index 5 (AC-005-1); play next A, enqueue B, C → A, B, C, then context (AC-005-2, FR-005-4); shuffle over 4 tracks plays each once then stops with repeat Off (AC-005-3, FR-005-5); shuffle off continues in original order from current; repeat One replays on `auto = true` but `next(false)` moves on (AC-005-4, FR-005-6); repeat All restarts and reshuffles; previous at 10 s restarts, at 2 s goes back (AC-005-5, FR-005-7); context is a frozen copy (FR-005-3); missing IDs are skipped (FR-005-13).
- [ ] **Step 2:** Run `cargo test --test play_queue -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement as pure logic (no I/O, no clock).
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(player): play queue with up next, shuffle and repeat`.

### Task 3: AudioEngine thread

**Files:**
- Create: `src-tauri/src/player/audio_engine.rs`, `src-tauri/src/player/audio_output.rs` (`AudioOutput` trait, `RodioOutput`, `NullAudioOutput`), `src-tauri/src/player/volume_curve.rs`, `src-tauri/src/types/engine.rs` (`EngineCommand`, `EngineEvent`), `src-tauri/tests/audio_engine.rs`, `src-tauri/tests/volume_curve.rs`
- Modify: `src-tauri/src/constants/timing.rs`

**Interfaces:**
- Consumes: `TrackDecoder`.
- Produces: `AudioEngine::spawn(output: Box<dyn AudioOutput>) -> (Sender<EngineCommand>, Receiver<EngineEvent>)`; events as described in Architecture; `preload(path)` appends the next decoder 2 s before the end (FR-005-9).

- [ ] **Step 1:** Tests with `NullAudioOutput` (renders samples as fast as a fake clock allows): `Load` + `Play` emits `Position` ticks and then `Finished`; `Pause` stops ticks; `Seek(2000)` makes the next `Position` ≥ 2000; preloaded next track starts with a gap under 50 ms of silent samples; `Load` of a truncated file emits `Error`; a simulated stream error emits `DeviceLost` and the engine accepts `Play` again afterwards (FR-005-14). `volume_curve.rs` tests: 0 → 0.0, 100 → 1.0, monotonic.
- [ ] **Step 2:** Run `cargo test --test audio_engine -- --test-threads=1`, then `cargo test --test volume_curve -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement the thread loop: `select!` on the command channel with a 250 ms tick for position.
- [ ] **Step 4:** Run both, one after the other: PASS.
- [ ] **Step 5:** Commit `feat(player): audio engine on its own thread`.

### Task 4: PlayerService, commands and events

**Files:**
- Create: `src-tauri/src/player/player_service.rs`, `src-tauri/src/player/play_history.rs`, `src-tauri/src/db/migrations/0003_plays.sql`, `src-tauri/src/commands/player.rs`, `src-tauri/tests/player_service.rs`
- Modify: `src-tauri/src/app/app_builder.rs` (create the engine and service, register commands), `src-tauri/src/app/app_state.rs`, `src-tauri/src/library/track_mapper.rs` (`play_count`, `last_error`)

**Interfaces:**
- Consumes: `PlayQueue`, `AudioEngine`, `TrackRepository` (resolve `TrackId` → absolute path, missing flag), `EventEmitter`, `Database`.
- Produces: all player commands from `interfaces.md` (`play_context`, `toggle_play`, `play`, `pause`, `next`, `previous`, `seek`, `set_volume`, `toggle_mute`, `set_shuffle`, `cycle_repeat`, `play_next`, `enqueue`, `remove_up_next`, `move_up_next`, `clear_up_next`, `jump_to`, `get_player_state`, `get_queue`), plus `PlayerService::play_external(path)` for a file outside the library, played alone and never stored (used by spec 010 FR-010-3); events `player:state`, `player:position`, `player:queue`, `player:error`. `PlayHistory::record(track_id, completed)` when a track ends or is skipped, `completed` when ≥ 50% played (FR-005-15). On `EngineEvent::Error`: emit `player:error` with "Couldn't play <title>: <reason>", set the track's `last_error`, advance; stop after 3 consecutive failures (FR-005-12).

- [ ] **Step 1:** Tests with `NullAudioOutput` and a temp database seeded with fixture tracks: `play_context` emits `player:state` with `playing = true`; position events arrive at about 4 per second of fake time (FR-005-11); `toggle_play` pauses; `seek` updates `position_ms`; volume and mute update state (FR-005-10); a truncated fixture in the middle of a context emits `player:error` and moves on; three truncated in a row stop playback (AC-005-8); a completed play writes `plays.completed = 1`; a missing file mid-context is skipped (FR-005-13).
- [ ] **Step 2:** Run `cargo test --test player_service -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement. The listener thread holds the `Mutex` only while updating state, never while sending to the engine.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(player): player service, commands and events`.

### Task 5: PlayerStateStore (save on quit, restore paused)

**Files:**
- Create: `src-tauri/src/player/player_state_store.rs`, `src-tauri/src/db/migrations/0004_player_state.sql`, `src-tauri/tests/player_state_store.rs`
- Modify: `src-tauri/src/player/player_service.rs` (`restore()` at start, `save()` on quit and every 15 s while playing as crash insurance), `src-tauri/src/app/app_builder.rs` (call `save()` from the exit handler)

**Interfaces:**
- Produces: `PlayerStateStore::save(&SavedSession)`, `PlayerStateStore::load() -> Option<SavedSession>`; `SavedSession` in `types/player.rs`.

- [ ] **Step 1:** Tests: save at 83 000 ms with a context, up next, shuffle on, repeat All, volume 40 → load returns the same; restore leaves `playing = false` (FR-005-16, AC-005-10 logic); a saved track that is now missing restores to the next present track at 0 ms.
- [ ] **Step 2:** Run `cargo test --test player_state_store -- --test-threads=1`: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run: PASS.
- [ ] **Step 5:** Commit `feat(player): save and restore the last session paused`.

### Task 6: Manual checks in the app

- [ ] **Step 1:** In `pnpm tauri dev` with the real library (read-only use): play all 12 `.m4a` files and one each of FLAC, OGG and WAV from the fixtures folder chosen in settings (AC-005-7).
- [ ] **Step 2:** AC-005-1 to AC-005-5 through the UI of spec 008 (or `invoke` from the dev console until 008 lands).
- [ ] **Step 3:** AC-005-9: close the window while playing; measure PSS of the app's process tree (P4 method; `scripts/measure-memory.sh` once spec 010 adds it) after 10 minutes; record in `tasks.md`.
- [ ] **Step 4:** AC-005-10: quit at about 1:23, restart, check track, position, queue, paused.
- [ ] **Step 5:** AC-005-11: unplug headphones (or switch the PipeWire default sink with `wpctl set-default`) during playback; playback pauses; Play resumes on the new device.
- [ ] **Step 6:** Commit `docs(player): record manual check results`.

## Coverage

| Requirement | Task |
|---|---|
| FR-005-1, FR-005-2 | 4 |
| FR-005-3 to FR-005-7 | 2 |
| FR-005-8 | 1 |
| FR-005-9 | 3 |
| FR-005-10, FR-005-11, FR-005-12, FR-005-15 | 3, 4 |
| FR-005-13 | 2, 4 |
| FR-005-14 | 3, 6 |
| FR-005-16 | 5 |
| FR-005-17 | 1, 6 |
| AC-005-1 to AC-005-5 | 2, 6 |
| AC-005-6 | 1 |
| AC-005-7 | 1, 6 |
| AC-005-8 | 1, 4 |
| AC-005-9 | 6 |
| AC-005-10 | 5, 6 |
| AC-005-11 | 3, 6 |
