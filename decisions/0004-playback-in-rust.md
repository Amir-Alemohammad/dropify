# ADR-0004: Audio playback in the Rust core with rodio and symphonia

## Status
Accepted (2026-12-02)

## Context
Tauri's WebView on Linux is WebKitGTK, and its `<audio>` element plays through GStreamer. On 2026-12-02 the owner's machine had GStreamer 1.24 but no AAC decoder (`gst-inspect-1.0` lists no `avdec_aac`, `faad` or `fdkaac`). 12 of the 68 library files are `.m4a` (AAC), so WebView playback would fail for them unless the owner installs extra codec packages. Playback in the WebView would also stop if the window is destroyed to save memory.

## Decision
Decode and play audio in the Rust core:
- `symphonia` decodes MP3, AAC in M4A, FLAC, Vorbis and WAV in pure Rust, with no system codecs.
- `rodio` outputs audio through `cpal` to ALSA, which PipeWire on Ubuntu 24.04 serves.
- A `PlayerService` in the core owns the queue, position, volume, shuffle and repeat, and sends events to the UI (spec 005).

## Consequences
- Every supported format plays on a stock Ubuntu install, with no codec packages.
- Music keeps playing with the window closed (P5).
- Seeking, gapless playback and position reporting are implemented in the core, not provided by the browser.
- Opus support needs a separate decoder crate (symphonia has none), so `.opus` is deferred (spec 002, open question).
