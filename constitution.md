# Dropify Constitution

These are the rules every spec, plan and task must follow. Specs cite them by ID, for example `(P2)`. If a spec needs to break one, the owner must approve the change here first.

## Principles

**P1. The library is a local folder; there is no Telegram connection.** Music comes only from files already on disk, by default `~/Downloads/Telegram Desktop` (ADR-0001). Dropify never logs in to Telegram, never calls the Telegram API and never downloads anything.

**P2. The owner's music files are never moved, renamed or deleted.** Telegram owns that folder. Dropify only reads the files, except when the owner explicitly saves a tag edit to a file (spec 003), and then it changes only the tags, never the audio.

**P3. Offline and private.** Dropify makes no network requests: no telemetry, no update checks, no cover-art or lyrics lookups, and fonts are bundled. Anything that needs the network is a later spec that the owner approves first.

**P4. Light on memory.** The owner's machine has limited RAM, so Dropify should stay small. Memory is measured as PSS (proportional set size: shared libraries split fairly between processes), summed over the `dropify` process and its WebKit child processes, read from `/proc/<pid>/smaps_rollup`. Targets (owner, 2026-12-02, after measuring the empty app at about 177 MB PSS with the window open and 59 MB PSS for the core alone): under 300 MB while playing with the window open, and under 140 MB with the window closed and music playing in the background (raised from 80 MB by the owner on 2026-12-10, after the installed 0.1.0 measured 128 MB hidden: about 56 MB of it is WebKit and GTK library code that stays loaded while the process lives). Heavy frameworks (for example Electron) are not used (ADR-0002).

**P5. The Rust core is the source of truth.** Library, playback, queue and settings live in the Rust core (ADR-0002). The interface displays that state and sends commands. Music keeps playing when the window is closed.

**P6. Persian and English text both display correctly.** Many titles are Persian, so every title, artist and playlist name renders with automatic text direction (`dir="auto"`), uses a font with Persian glyphs, and search treats Arabic and Persian letter variants as equal (spec 006).

**P7. Nothing is guessed silently.** When Dropify guesses a title or artist from a file name, the interface shows that it is a guess, and the owner can correct it (spec 003). Tracks without a usable name are listed under "Needs tags".

**P8. The prototype is the design reference.** `docs/design/prototype.html` defines the layout, colors, type and interactions. A spec that changes the look updates the prototype or says why it differs.

**P9. Clean code.** Code stays readable, maintainable and scalable:
- Prefer object-oriented design: logic lives in classes (Rust structs with `impl` blocks and traits; TypeScript classes for interface services). Plain functions only when a class does not fit, and then in their own file.
- Types and interfaces live in `types/` folders, constants in `constants/` folders, helpers in their own files, never at the top of a service file.
- One responsibility per file and class. Large services are split (for example queries, mapping and actions).
- Small, well-named methods, no duplicated logic, and the existing structure and naming are followed.

**P10. Tests run one file at a time.** The machine is memory-limited, so tests run one file per command, with parallelism off (`cargo test --test <name> -- --test-threads=1`, `vitest run <file> --no-file-parallelism`). The whole suite is never run in one command.

**P11. Ubuntu first.** The target is Ubuntu 24.04 LTS on x86_64 with GNOME. Other Linux desktops, Windows and macOS are not goals for the first release.
