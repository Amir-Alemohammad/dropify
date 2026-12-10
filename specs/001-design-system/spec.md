# Spec 001: Design system

## Summary

This spec turns the prototype (`docs/design/prototype.html`, P8) into the app's design system: color tokens for dark and light themes, bundled fonts with Persian glyphs, the type scale, spacing, icons, the app shell layout and how it adapts to narrow windows.

## Release

First release.

## Users and scenarios

- **Owner listening in the evening:** the app follows the Ubuntu dark style and is easy on the eyes.
- **Owner with a Persian track list:** Persian and English titles sit side by side in the same list, each in the right direction, without broken letters.
- **Owner with a half-screen window:** the layout still works at 600 px wide.

## Functional requirements

- FR-001-1: Colors are CSS variables in `src/styles/tokens.css`, copied from the prototype:

  | Token | Light | Dark | Use |
  |---|---|---|---|
  | `--bg` | `#F5F4F8` | `#14121B` | window background |
  | `--surface` | `#FFFFFF` | `#1C1A25` | sidebar cards, queue, player bar, dialogs |
  | `--surface-2` | `#ECEAF2` | `#272434` | hover, inputs |
  | `--fg` | `#1C1A26` | `#ECEAF2` | text |
  | `--muted` | `#676377` | `#9B97AA` | secondary text |
  | `--line` | `#E0DDE8` | `#302C3D` | borders |
  | `--accent` | `#B8741A` | `#EBA94A` | saffron accent (kept by the owner, 2026-12-02): play state, current item, primary buttons |
  | `--warn` | `#B04A28` | `#E48B66` | "Needs tags" and unknown artist |
  | `--fresh` | `#237A5A` | `#5CC79E` | "New" badge, watching-folder dot |
- FR-001-2: Theme setting: System (default), Light, Dark. System follows the GNOME color scheme (`prefers-color-scheme` in WebKitGTK). The choice is saved in settings.
- FR-001-3: Fonts are bundled in the app (P3), with no Google Fonts requests:
  - Body and track text: Vazirmatn (Latin and Persian glyphs), weights 400, 500, 600, 700.
  - Display (view titles, logo word): Bricolage Grotesque 500 and 700, falling back to Vazirmatn for Persian.
  - Numbers in columns (durations, counts): JetBrains Mono 400, with tabular figures.
  All three are under the SIL Open Font License; the license files ship with the app.
- FR-001-4: Every element that shows a title, artist, file name or playlist name uses `dir="auto"` (P6).
- FR-001-5: Type scale: view title 24-34 px (scales with width), body 14 px, secondary 12.5 px, labels 11 px uppercase with 0.08em letter spacing.
- FR-001-6: Icons are inline SVG line icons (1.8 px stroke) from one icon component, matching the prototype's set: library, clock, users, tag, heart, list, plus, search, play, pause, next, previous, shuffle, repeat, repeat-one, queue, volume, more, edit, play-next, close, folder.
- FR-001-7: The app shell has four areas: sidebar (248 px), main view, queue drawer (300 px, toggled), and the player bar (84 px) along the bottom.
- FR-001-8: Narrow windows:
  - At 1100 px wide and below, the date column hides and the queue becomes an overlay drawer.
  - At 760 px and below, the sidebar becomes a row of tabs at the top, the track list shows cover, title and artist with a ⋯ button, and the player bar grows to two rows.
- FR-001-9: Track covers: the embedded cover art from the file's tags when present (spec 003); otherwise a gradient square with the artist's (or title's) initials, colored from a hash of the name, as in the prototype.
- FR-001-10: Focus is always visible (2 px accent outline). Every control is reachable by keyboard, and icon-only buttons have an accessible name.
- FR-001-11: Animations (equalizer bars on the playing row, the watching-folder pulse) stop when the system's reduced-motion setting is on.
- FR-001-12: The logo mark is a rounded square in the accent color with the drawn "Drop Note" glyph (a falling drop that is also a music note; owner choice, 2026-12-10, replacing the letter D), next to the word "Dropify" in the display font (ADR-0007). The same mark is used for the app icon at 32, 64, 128, 256 and 512 px (spec 010).

## Acceptance criteria

- AC-001-1: With Ubuntu set to dark style and the theme on System, the app shows the dark tokens; switching Ubuntu to light style while the app runs switches the app too.
- AC-001-2: Choosing Light in settings keeps the app light even when Ubuntu is dark, and the choice survives a restart.
- AC-001-3: With the network turned off, all three fonts render (no fallback font is visible in the logo, titles or durations).
- AC-001-4: A list with `Sara Vahdat - Nightfall` and a Persian title such as `سارا وحدت - شبانه` shows the Persian one right-aligned and correctly joined, and the English one left-aligned.
- AC-001-5: At 1280, 1000 and 600 px window widths, the layout matches FR-001-7 and FR-001-8 with no horizontal scroll.
- AC-001-6: Pressing Tab moves through sidebar, search, sort, track rows and player controls with a visible focus ring.
- AC-001-7: A track with embedded cover art shows it; a track without shows the initials gradient.

## Open questions

- Resolved 2026-12-10: the owner chose the drawn "Drop Note" mark (docs/design/logo/) instead of the letter D.
