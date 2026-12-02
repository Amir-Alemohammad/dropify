# ADR-0003: React, TypeScript and Vite for the interface

## Status
Accepted (2026-12-02)

## Context
The prototype (`docs/design/prototype.html`) is plain HTML, CSS and JavaScript organised in classes. The real interface needs components (track rows, menus, dialogs), state that follows core events, and type safety for command and event payloads.

## Decision
Use React 18 with TypeScript and Vite inside Tauri. Styling uses plain CSS with the prototype's CSS variables (spec 001), with no CSS framework. Calls to the core go through TypeScript service classes (for example `PlayerService`, `LibraryService`) that wrap Tauri `invoke` and `listen` (P9). Unit tests use Vitest, one file per run (P10).

## Consequences
- The prototype's layout and CSS carry over with little change.
- React adds some memory over plain DOM code. This is acceptable within P4, and is checked in spec 010.
- Long track lists need a virtualised list if the library grows past about 2,000 tracks (proposed, spec 006).
