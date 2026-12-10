# Spec 010 Packaging and Release: Tasks

Plan: [plan.md](plan.md). Tags: `[assistant]` done by the assistant, `[owner]` done by the owner.

- [x] [assistant] Task 1: Bundle configuration, desktop entry and icons (FR-010-1, FR-010-2, FR-010-4; AC-010-1)
- [x] [assistant] Task 2: Open audio files from the file manager (FR-010-3; AC-010-4)
- [x] [assistant] Task 3: Version sync script and changelog (FR-010-5, FR-010-6)
- [x] [assistant] Task 4: Memory measurement script and release checklist (FR-010-7, FR-010-8; AC-010-5)
- [ ] [assistant] Task 5: First release 0.1.0 (FR-010-9, FR-010-10, FR-010-12; AC-010-2, AC-010-3, AC-010-6)
- [ ] [owner] Install the `.deb`, upgrade to 0.1.1, then remove it, using the commands the assistant gives (AC-010-2, AC-010-3, AC-010-6)
- [x] [owner] Answer: `.deb` and AppImage (proposed), Flatpak later?
- [ ] [owner] Before any public release: decide on publishing; the name "Dropify" is checked for conflicts and the licenses are listed (FR-010-11)

## Notes

- Answer (2026-12-10): `.deb` and AppImage, as proposed (R115); Flatpak later.
- Before Task 1, two spec 009 leftovers were fixed (R116): quit waits at most 500 ms for the suspend inhibitor to be released, and UI preferences are saved within 300 ms and flushed when the window hides.
- Release build (2026-12-10): `Dropify_0.1.0_amd64.deb` (9.6 MB) and `Dropify_0.1.0_amd64.AppImage` (86 MB). The file names start with a capital D (from the product name) and the desktop file is `Dropify.desktop`; on this X11 session `StartupWMClass=dropify` matches the window.
- Owner check on the installed `.deb` (2026-12-10): installed with apt, Dropify in the app grid with the note icon, scans and plays the library, keeps playing with the window closed and comes back from the dock on the same view, and a second `dropify` brings the existing window forward (AC-010-2; spec 009 AC-009-4 and AC-009-5).
- Not yet checked (the owner asked to push first): hidden-window memory measurement (AC-005-9, AC-010-5), Ctrl+Q, lock screen, a download notification with the window closed, suspend inhibit (AC-009-7), volume after a restart, Open With from Files (AC-010-4), upgrade to 0.1.1 (AC-010-3) and `apt remove` (AC-010-6). Task 5 (tag `v0.1.0`) is not done, and the full one-file-at-a-time test sweep and the final whole-branch review were not run.
