# ADR-0006: SQLite library database with rusqlite

## Status
Accepted (2026-12-02)

## Context
Dropify needs to remember tracks, tags, overrides, likes, playlists, play counts and when each file was first seen, and to search and sort quickly without reading every file at start.

## Decision
Use SQLite through `rusqlite` (bundled SQLite build). The database lives at `$XDG_DATA_HOME/dropify/library.db` (default `~/.local/share/dropify/library.db`). Settings live in `$XDG_CONFIG_HOME/dropify/settings.toml`. Schema changes go through numbered migrations embedded in the binary and run at start, inside a transaction (spec 002).

## Consequences
- Start is fast: the library loads from the database, then a scan reconciles it with the disk.
- One small file to back up. Deleting it resets the library but never touches the music (P2).
- Only the core opens the database. The UI never queries it directly (P5).
