# Spec 000 Project Setup: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner.

## Before building

- [x] [owner] Install the missing build and check tools: `sudo apt install libasound2-dev playerctl pv inotify-tools`
- [ ] [owner] Confirm the app ID `app.dropify.Dropify` and the system title bar (spec 000 open questions; saying nothing keeps the proposal)

## Build

- [x] [assistant] Task 1: Scaffold Tauri 2 app, toolchain and lint (AC-000-1 window, AC-000-4)
- [x] [assistant] Task 2: Core module skeleton, AppPaths and AppBuilder (AC-000-2)
- [x] [assistant] Task 3: AppError, shared types export and the app_version command (AC-000-3, AC-000-5)
- [x] [assistant] Task 4: Logging and SettingsStore (AC-000-6)
- [x] [assistant] Task 5: Empty shell UI, EventEmitter and memory baseline (AC-000-1)
- [x] [assistant] Task 6: Audio test fixtures (used by specs 002, 003, 005)
- [x] [assistant] Task 7: README developer section

## Review

- [ ] [owner] Run `pnpm dev` and see the empty Dropify window with its version shown (AC-000-1, AC-000-5)
- [ ] [owner] Check `~/.local/state/dropify/dropify.YYYY-MM-DD.log` exists after a start (AC-000-6)

## Notes

- Idle memory baseline of the empty app (Task 5, `pnpm dev` debug build, about 2.5 minutes after launch, Ubuntu, WebKitGTK): `dropify` core RSS 158 MB, WebKitWebProcess RSS 196 MB, WebKitNetworkProcess RSS 55 MB (about 409 MB total). Dev mode (debug Rust build, Vite dev server) is not representative of a release build; re-measure with `pnpm build` for the real P4 figure.
- Release baseline (final review, `pnpm tauri build --no-bundle`, binary `src-tauri/target/release/dropify`, 60 s after launch, window open, RSS from `ps`): `dropify` core 149 MB (152132 KB), WebKitWebProcess 181 MB (185860 KB), WebKitNetworkProcess 49 MB (49720 KB); total about 379 MB (387712 KB). RSS counts shared WebKitGTK/GTK library pages in every process, so it overstates use; P4 is now measured as PSS (next line).
- Fixture tone-vbr.mp3 is 150 s (controller ruling R11, for spec 005 AC-005-6), not 30 s as the plan said.
- PSS baseline (release build, window open, 60 s; owner chose to set P4 from this, 2026-12-02): dropify 58.6 MB, WebKitWebProcess 101.7 MB, WebKitNetworkProcess 16.7 MB, total about 177 MB PSS (private 134 MB). New P4 targets: under 300 MB window open, under 80 MB hidden.
