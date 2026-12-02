# Dropify logo mark

`dropify-mark.svg` is the single source for every app icon (`scripts/make-icons.sh`).

- Rounded square `#EBA94A` (dark-theme `--accent`), corner radius 134 of 448 (30%, the in-app sidebar mark's 9px of 30px).
- "D" in `#1A1408` (dark-theme `--accent-fg`), an outline path taken from Bricolage Grotesque Bold (`src/assets/fonts/BricolageGrotesque-Bold.woff2`) with fontTools (`SVGPathPen` + `TransformPen`, scaled to 240 units cap height, centred). No `<text>`: the icon needs no installed font.
- viewBox 512 with a 32 unit transparent margin (6.25%) on each side, so the icon sits at the same visual size as other GNOME app icons.
- The sidebar mark renders the "D" in the body font (Vazirmatn 700); the icon uses Bricolage Bold, the display/brand font.
