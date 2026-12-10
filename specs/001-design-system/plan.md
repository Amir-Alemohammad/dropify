# Spec 001 Design System: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The prototype's look in the real app: color tokens for light and dark, a theme setting (System, Light, Dark), bundled Vazirmatn, Bricolage Grotesque and JetBrains Mono, the type scale, the icon set, the app shell layout with its narrow-window behaviour, generated covers, focus and reduced-motion rules, and the Dropify logo and app icons.

**Architecture:** All design values live in CSS: `src/styles/tokens.css` (custom properties on `:root`, a `prefers-color-scheme: dark` block guarded by `:root:not([data-theme="light"])`, and `:root[data-theme="dark"]`), `fonts.css` (`@font-face` for bundled WOFF2 files), `base.css` (reset, focus, reduced motion) and one CSS file per component. The theme choice comes from `Settings.theme` (spec 000); a `ThemeController` class in `src/services/` sets or removes `data-theme` on `<html>`. Icons are one `Icon` component backed by a path map in `src/constants/icons.ts`. Covers are one `Cover` component that shows `Track.cover_path` (through Tauri's asset protocol) or an initials gradient computed by `utils/coverGradient.ts` and `utils/initials.ts`. Layout is CSS grid in `AppShell` with media queries at 1100 px and 760 px, ported from `docs/design/prototype.html`.

**Tech Stack:** React 18, TypeScript, plain CSS custom properties, WOFF2 fonts (OFL), Tauri asset protocol (`convertFileSrc`) for cover files, Vitest + Testing Library (jsdom) for unit tests, ImageMagick or `rsvg-convert` (from `librsvg2-bin`, installed) for app icon PNGs.

**Spec:** `specs/001-design-system/spec.md` (constitution P3, P6, P8, P9, P10; ADR-0003, ADR-0007). Visual reference: `docs/design/prototype.html`.

## Global Constraints

- Token values exactly as the table in FR-001-1 (saffron accent kept by the owner, 2026-12-02). No literal color in component CSS; every color is `var(--token)`.
- Fonts are bundled under `src/assets/fonts/` with their OFL license files; no request to `fonts.googleapis.com` or any other host (P3). Fallbacks: Vazirmatn then `system-ui, sans-serif`; JetBrains Mono then `ui-monospace, monospace`.
- Every element showing a title, artist, file name or playlist name has `dir="auto"` (P6). `TrackRow`, `Cover` title text, `PlayerBar` and `Sidebar` playlist items are checked by tests.
- Layout widths exactly: sidebar 248 px, queue drawer 300 px, player bar 84 px (128 px at 760 px and below); breakpoints 1100 px and 760 px.
- Clean code (P9): `ThemeController` class; helpers one per file in `utils/`; icon paths in `constants/icons.ts`; component types in `types/ui.ts`.
- Tests one file at a time: `pnpm vitest run <file> --no-file-parallelism`.

## Review Focus

1. **Three theme states:** System with no `data-theme`, explicit Light over a dark OS, explicit Dark over a light OS; no color defined only in a dark block (Task 1).
2. **WebKitGTK font loading:** the bundled fonts load offline inside the Tauri window, not only in a browser (Task 2).
3. **Persian shaping:** Persian titles join correctly and align right inside left-to-right rows (Task 3).
4. **Narrow windows:** no horizontal scroll at 600 px; the player bar's two-row layout does not hide controls (Task 4).
5. **Cover file access:** the asset protocol scope allows only the cover cache folder, nothing else on disk (Task 5).

---

### Task 1: Color tokens and ThemeController

**Files:**
- Create: `src/styles/tokens.css`, `src/styles/base.css`, `src/services/ThemeController.ts`, `src/services/__tests__/ThemeController.test.ts`, `src/constants/theme.ts`
- Modify: `src/main.tsx` (import styles, start `ThemeController`), `src/state/useUiStore.ts`

**Interfaces:**
- Consumes: `Settings.theme: ThemeChoice` and event `settings:changed` (spec 000).
- Produces: `ThemeController.apply(choice: ThemeChoice): void` (System removes `data-theme`; Light and Dark set it), `ThemeController.start(settingsService)` (applies the saved choice, listens to `settings:changed`). Tokens: `--bg`, `--surface`, `--surface-2`, `--fg`, `--muted`, `--line`, `--accent`, `--accent-fg`, `--accent-soft`, `--warn`, `--warn-soft`, `--fresh`, `--fresh-soft`, `--shadow`, font tokens `--font-display`, `--font-body`, `--font-mono`, layout tokens `--sidebar-w`, `--queue-w`, `--player-h`.

- [ ] **Step 1:** Write `ThemeController.test.ts`: `apply("System")` leaves no `data-theme`; `apply("Light")` sets `light`; `apply("Dark")` sets `dark`; a `settings:changed` event with a new theme re-applies.
- [ ] **Step 2:** Run `pnpm vitest run src/services/__tests__/ThemeController.test.ts --no-file-parallelism`: FAIL.
- [ ] **Step 3:** Port tokens from the prototype into `tokens.css`; write `base.css` (reset, `body` background from `--bg`, 2 px accent focus outline, `prefers-reduced-motion` stops animations, FR-001-10, FR-001-11); implement `ThemeController`.
- [ ] **Step 4:** Run the test: PASS. In `pnpm dev`, switch Ubuntu between light and dark style with the theme on System and see the app follow (AC-001-1); set Light in `settings.toml` and restart (AC-001-2).
- [ ] **Step 5:** Commit `feat(ui): color tokens and theme controller`.

### Task 2: Bundled fonts and type scale

**Files:**
- Create: `src/assets/fonts/` (Vazirmatn 400/500/600/700, Bricolage Grotesque 500/700, JetBrains Mono 400 as WOFF2, plus `OFL-Vazirmatn.txt`, `OFL-BricolageGrotesque.txt`, `OFL-JetBrainsMono.txt`), `src/styles/fonts.css`, `src/styles/typography.css`
- Modify: `src/main.tsx`

**Interfaces:**
- Produces: classes `.t-view-title` (24-34 px with `clamp`, display font, `text-wrap: balance`), `.t-body` (14 px), `.t-secondary` (12.5 px), `.t-label` (11 px, uppercase, 0.08em), `.num` (mono, `tabular-nums`) (FR-001-5).

- [ ] **Step 1:** Download the WOFF2 files once from the fonts' official GitHub releases (not from Google Fonts at runtime), with licenses; record source URLs and versions in `src/assets/fonts/README.md`.
- [ ] **Step 2:** Write `fonts.css` and `typography.css`.
- [ ] **Step 3:** With networking off (`nmcli networking off`), run `pnpm dev`; check in the Tauri window's inspector that all three families are used, not fallbacks (AC-001-3). Turn networking back on.
- [ ] **Step 4:** Commit `feat(ui): bundled fonts and type scale`.

### Task 3: Icon component and bidirectional text

**Files:**
- Create: `src/constants/icons.ts`, `src/components/Icon.tsx`, `src/components/__tests__/Icon.test.tsx`, `src/components/BidiText.tsx`, `src/components/__tests__/BidiText.test.tsx`

**Interfaces:**
- Produces: `ICON_PATHS: Record<IconName, string>` for the 22 icons of FR-001-6 (ported from the prototype); `<Icon name label?>` renders an inline SVG with `aria-hidden` unless `label` is given. `<BidiText as? text>` renders text with `dir="auto"` and ellipsis styling; every later component uses it for names (FR-001-4).

- [ ] **Step 1:** Write tests: every `IconName` renders a path; `label` sets `role="img"` and `aria-label`; `BidiText` always sets `dir="auto"`.
- [ ] **Step 2:** Run each test file alone: FAIL. Implement. Run each: PASS.
- [ ] **Step 3:** Temporary dev check: render `Sara Vahdat - Nightfall` and `سارا وحدت - شبانه` in two `BidiText` rows; the Persian row is right-aligned and joined (AC-001-4). Remove the dev check.
- [ ] **Step 4:** Commit `feat(ui): icon set and bidirectional text component`.

### Task 4: App shell layout and narrow windows

**Files:**
- Create: `src/styles/layout.css`, `src/layout/QueueDrawer.tsx` (empty drawer frame; content in spec 008), `src/layout/__tests__/AppShell.layout.test.tsx`
- Modify: `src/layout/AppShell.tsx`, `src/layout/Sidebar.tsx` (brand mark "D" and word "Dropify", FR-001-12), `src/layout/PlayerBar.tsx`, `src/layout/ViewHeader.tsx`

**Interfaces:**
- Produces: grid areas `side main queue / player player player` (FR-001-7); at 1100 px and below the queue drawer overlays and the date column hides; at 760 px and below the sidebar becomes a tab row and the player bar two rows (FR-001-8). `useUiStore.queueOpen: boolean`.

- [ ] **Step 1:** Write `AppShell.layout.test.tsx`: the four regions render; the queue drawer is hidden unless `queueOpen`; the brand shows "Dropify" and the mark "D".
- [ ] **Step 2:** Run alone: FAIL. Port layout CSS from the prototype. Run: PASS.
- [ ] **Step 3:** In `pnpm dev`, resize to 1280, 1000 and 600 px: layout matches FR-001-7 and FR-001-8, no horizontal scroll (AC-001-5). Tab through sidebar, header, player bar with a visible focus ring (AC-001-6; full check after spec 006 adds rows).
- [ ] **Step 4:** Commit `feat(ui): app shell layout with narrow-window rules`.

### Task 5: Cover component

**Files:**
- Create: `src/utils/initials.ts`, `src/utils/coverGradient.ts`, `src/utils/__tests__/initials.test.ts`, `src/utils/__tests__/coverGradient.test.ts`, `src/components/Cover.tsx`, `src/components/__tests__/Cover.test.tsx`, `src/styles/cover.css`
- Modify: `src-tauri/tauri.conf.json` and `src-tauri/capabilities/default.json` (asset protocol enabled, scope `$CACHE/dropify/covers/**` only)

**Interfaces:**
- Consumes: `Track.cover_path`, `Track.artist`, `Track.title` (types from spec 002/003 once generated; the component takes plain props `coverPath?`, `label`).
- Produces: `initials(label): string` (first letters of the first two words, letters and digits only, upper-cased; `?` for empty); `coverGradient(label): { from, to }` (stable hue from a string hash, same formula as the prototype); `<Cover coverPath? label size>` shows the image through `convertFileSrc`, or the gradient with initials, and falls back to the gradient if the image fails to load (FR-001-9).

- [ ] **Step 1:** Write the three test files: `initials("Sara Vahdat") === "AT"`, `initials("044K") === "0"`, Persian input gives its first letters; `coverGradient` is stable for the same input and differs for different inputs; `Cover` renders `<img>` with a path and the gradient without one, and switches to the gradient on image error.
- [ ] **Step 2:** Run each alone: FAIL. Implement. Run each: PASS.
- [ ] **Step 3:** AC-001-7 is checked in the app after spec 003 Task 5 fills the cover cache (`fixtures/audio/cover.m4a` shows its cover; `tone.mp3` shows initials).
- [ ] **Step 4:** Commit `feat(ui): cover component with generated fallback`.

### Task 6: Logo mark and app icons

**Files:**
- Create: `docs/design/logo/dropify-mark.svg` (rounded square in `#EBA94A` with a "D" converted to outlines), `scripts/make-icons.sh` (renders 32, 64, 128, 256, 512 px PNGs with `rsvg-convert`), `src-tauri/icons/` (generated PNGs and `icon.png`)
- Modify: `src-tauri/tauri.conf.json` (`bundle.icon` list)

- [ ] **Step 1:** Draw the SVG (text converted to a path so it never depends on installed fonts).
- [ ] **Step 2:** Run `scripts/make-icons.sh docs/design/logo/dropify-mark.svg src-tauri/icons`; check the five sizes exist with `file`.
- [ ] **Step 3:** `pnpm dev`: the dock and window show the new icon (FR-001-12; installed launcher checked in spec 010).
- [ ] **Step 4:** Commit `feat: dropify logo mark and app icons`.

## Coverage

| AC | Task |
|---|---|
| AC-001-1 | 1 |
| AC-001-2 | 1 |
| AC-001-3 | 2 |
| AC-001-4 | 3 |
| AC-001-5 | 4 |
| AC-001-6 | 4 (shell), completed in spec 006 |
| AC-001-7 | 5, checked after spec 003 Task 5 |

FR-001-1, FR-001-2: Task 1. FR-001-3, FR-001-5: Task 2. FR-001-4, FR-001-6: Task 3. FR-001-7, FR-001-8: Task 4. FR-001-9: Task 5. FR-001-10, FR-001-11: Task 1 (`base.css`). FR-001-12: Tasks 4 and 6.
