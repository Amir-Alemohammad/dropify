# Dropify

Dropify is a desktop music player for Ubuntu. Its library is the music the owner downloads from Telegram into `~/Downloads/Telegram Desktop`. It plays those files, cleans up their messy names, picks up new downloads on its own and works fully offline.

This repository holds the spec set (written first) and, later, the code (built second), using spec-driven development.

## How the spec set works

- `constitution.md` holds the principles every spec, plan and task must follow. Specs cite them by ID, for example `(P2)`.
- `glossary.md` defines the terms used across the specs.
- `decisions/` holds one ADR per decision (Status, Context, Decision, Consequences).
- `specs/<NNN>-<name>/` holds one feature each, flowing spec -> plan -> tasks:
  - `spec.md`: what and why (functional requirements `FR-NNN-n`, acceptance criteria `AC-NNN-n`).
  - `plan.md`: how it is built in this stack (Rust core + React UI).
  - `tasks.md`: an ordered checklist, each task tagged `[owner]` or `[assistant]`.
- Numbering: 000-099 are first-release features; 100+ are later features.
- `docs/design/` holds the design doc, the shared interfaces every plan builds on (`interfaces.md`: modules, types, commands, events, tests), and the clickable prototype (`prototype.html`, also published at https://claude.ai/artifact/2ff5zFQpxCoF5jXP6Rq8fS).
- `docs/open-questions.md` collects questions only the owner can answer; `docs/owner-answers.md` records the answers and where they were applied.
- `docs/release-checklist.md` is the list of checks before each release (spec 010).

Values marked "(proposed)" are the assistant's suggestions and wait for the owner to confirm them.

## Workflow

1. The owner reviews each `spec.md` and answers `docs/open-questions.md`.
2. Each spec has a `plan.md` and `tasks.md`; the owner reviews them with the spec. Shared names come from `docs/design/interfaces.md`.
3. Code is built task by task. A task is done when its acceptance criteria pass.
4. A spec changes before the code does: if the code needs to differ, the spec is updated first.

## Planned code layout

The code lives in this same folder once spec 000 is built (see `specs/000-project-setup/spec.md`):

```
dropify/
  src-tauri/   Rust core: library, tags, watcher, player, desktop integration
  src/         React + TypeScript interface
  specs/ decisions/ docs/   this spec set
```

## Status

| Spec | Title | Release | spec.md | plan.md | tasks.md |
|---|---|---|---|---|---|
| `000-project-setup` | Project setup | first | ready for review | ready for review | ready for review |
| `001-design-system` | Design system | first | ready for review | ready for review | ready for review |
| `002-library-scan` | Library scan and database | first | ready for review | ready for review | ready for review |
| `003-names-and-tags` | Track names and tags | first | ready for review | ready for review | ready for review |
| `004-folder-watcher` | Folder watcher | first | ready for review | ready for review | ready for review |
| `005-playback-engine` | Playback engine | first | ready for review | ready for review | ready for review |
| `006-library-views-and-search` | Library views and search | first | ready for review | ready for review | ready for review |
| `007-playlists-and-likes` | Playlists and likes | first | ready for review | ready for review | ready for review |
| `008-now-playing-and-queue` | Now playing bar and queue | first | ready for review | ready for review | ready for review |
| `009-desktop-integration` | Ubuntu desktop integration | first | ready for review | ready for review | ready for review |
| `010-packaging-and-release` | Packaging and release | first | ready for review | ready for review | ready for review |
