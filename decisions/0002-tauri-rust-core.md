# ADR-0002: Tauri 2 with a Rust core

## Status
Accepted (2026-12-02)

## Context
Dropify is an Ubuntu desktop app with a custom look (the prototype, P8), local file access, audio playback and desktop integration. The owner's machine has 15 GB RAM with about 6.5 GB free in normal use, and the owner wants memory use kept low (P4). Rust 1.98, Node 23 and pnpm are already installed.

Options considered:
- **Tauri 2 (Rust core + web UI in the system WebView, WebKitGTK on Linux):** small binary (about 10 MB), low memory, and the prototype's HTML and CSS carry over.
- **Electron (Node + bundled Chromium):** easiest web stack and reliable codecs, but 150 MB+ memory idle and a large bundle. Rejected (P4).
- **GTK4 + libadwaita (Python or Rust):** native GNOME look and low memory, but the prototype design would need to be rebuilt, and audio would rely on GStreamer, which has no AAC decoder installed on this machine. Rejected.

## Decision
Build Dropify with Tauri 2. The Rust core (`src-tauri/`) owns the library, tags, folder watching, playback, settings and desktop integration (P5). The UI (`src/`, ADR-0003) displays state and sends commands. The owner approved "the Rust" stack on 2026-12-02.

## Consequences
- Memory and bundle size stay low.
- The UI is web code inside WebKitGTK, so it must not rely on Chromium-only CSS or APIs. It is tested in the real app window, not only in a browser.
- Audio is not played by the WebView (ADR-0004).
- The core and UI talk through Tauri commands and events, so their shared data types need matching definitions in both languages (spec 000).
