# Dropify logo mark

`dropify-mark.svg` is the single source for every app icon (`scripts/make-icons.sh`).

- The mark is "Drop Note", chosen by the owner on 2026-12-10: a falling drop that is also a music note. The drop is the note head, a stem rises from it, and a flag curls off the top.
- Rounded square `#EBA94A` (dark-theme `--accent`), corner radius 134 of 448 (30%, the in-app sidebar mark's 9px of 30px).
- Glyph in `#1A1408` (dark-theme `--accent-fg`), drawn as filled shapes (two paths and a rect) in a 100 unit box, scaled to 78% of the tile and centred. No font and no `<text>`: the icon needs nothing installed.
- viewBox 512 with a 32 unit transparent margin (6.25%) on each side, so the icon sits at the same visual size as other GNOME app icons.
- Tray glyph: `src-tauri/icons/tray/dropify-tray.svg` is the glyph alone, light `#F2F2F2` on transparent, square with a small margin, for the dark Ubuntu top bar. `dropify-tray-44.png` is rendered from it (command in the SVG comment) and embedded by `src-tauri/src/constants/tray.rs`.
- App icon PNGs: `scripts/make-icons.sh docs/design/logo/dropify-mark.svg src-tauri/icons` renders 32, 64, 128, 256 and 512 px with rsvg-convert or ImageMagick.
- The sidebar mark (`src/components/BrandMark.tsx`) draws the same glyph as inline SVG, with `--accent` for the tile and `--accent-fg` for the glyph so both themes work.
