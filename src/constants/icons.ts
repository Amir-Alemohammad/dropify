import type { IconName } from "../types/ui";

export const ICON_NAMES = [
  "library",
  "clock",
  "users",
  "tag",
  "heart",
  "list",
  "plus",
  "search",
  "play",
  "pause",
  "next",
  "previous",
  "shuffle",
  "repeat",
  "repeat-one",
  "queue",
  "volume",
  "more",
  "edit",
  "play-next",
  "close",
  "folder",
  "refresh",
  "settings",
] as const;

/** Default icon edge length in px. */
export const ICON_DEFAULT_SIZE = 18;

/** SVG path data on a 24x24 grid, ported from docs/design/prototype.html (circles written as arcs). */
export const ICON_PATHS: Record<IconName, string> = {
  library: "M4 4v16M8 4v16M12 5l4 15M17 4.5l3 15",
  clock: "M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0-17 0M12 7.5V12l3 2",
  users:
    "M5.5 8a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0-7 0M3 20c0-3.3 2.7-6 6-6s6 2.7 6 6M16 4.5a3.5 3.5 0 0 1 0 7M21 20c0-2.6-1.6-4.8-4-5.6",
  tag: "M3 12V4h8l10 10-8 8zM6.1 8.5a1.4 1.4 0 1 0 2.8 0a1.4 1.4 0 1 0-2.8 0",
  heart: "M12 20s-7.5-4.6-7.5-10.2A4.3 4.3 0 0 1 12 7a4.3 4.3 0 0 1 7.5 2.8C19.5 15.4 12 20 12 20z",
  list: "M4 6h11M4 12h11M4 18h7M18 15v6M15 18h6",
  plus: "M12 5v14M5 12h14",
  search: "M4.5 11a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0-13 0M20 20l-4.2-4.2",
  play: "M7 4.5v15l12-7.5z",
  pause: "M7 4.5h3.5v15H7zM13.5 4.5H17v15h-3.5z",
  next: "M5 5v14l10-7zM18 5v14",
  previous: "M19 5v14L9 12zM6 5v14",
  shuffle:
    "M3 7h3.5c4 0 6 10 10 10H21M3 17h3.5c1.6 0 2.8-1.5 3.9-3.4M13.6 9.4C14.7 7.5 15.9 7 17.5 7H21M18 4l3 3-3 3M18 14l3 3-3 3",
  repeat: "M4 11V9a3 3 0 0 1 3-3h13M17 3l3 3-3 3M20 13v2a3 3 0 0 1-3 3H4M7 21l-3-3 3-3",
  // Not in the prototype: the repeat arrows plus a "1".
  "repeat-one":
    "M4 11V9a3 3 0 0 1 3-3h13M17 3l3 3-3 3M20 13v2a3 3 0 0 1-3 3H4M7 21l-3-3 3-3M11 10.5l1.5-1v5.5",
  queue: "M4 6h16M4 12h16M4 18h9M17 16v5l4-2.5z",
  volume: "M4 9.5h3.5L12 5.5v13l-4.5-4H4zM16 9a4 4 0 0 1 0 6M18.5 6.5a7.5 7.5 0 0 1 0 11",
  more: "M4.3 12a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0-2.4 0M10.8 12a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0-2.4 0M17.3 12a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0-2.4 0",
  edit: "M4 20h4L19 9l-4-4L4 16zM13.5 6.5l4 4",
  "play-next": "M4 6h10M4 12h10M4 18h6M18 9v10M15 16l3 3 3-3",
  close: "M6 6l12 12M18 6L6 18",
  folder:
    "M3 6.5A1.5 1.5 0 0 1 4.5 5H9l2 2.5h8.5A1.5 1.5 0 0 1 21 9v9a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18z",
  // Not in the prototype: a circular arrow, for Rescan in a narrow window.
  refresh: "M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7",
  // Not in the prototype: a toothed gear (8 teeth) with a centre hole, for the settings button.
  settings:
    "M10.38 4.98L10.51 2.62L13.49 2.62L13.62 4.98A7.2 7.2 0 0 1 15.82 5.89L17.58 4.31L19.69 6.42L18.11 8.18A7.2 7.2 0 0 1 19.02 10.38L21.38 10.51L21.38 13.49L19.02 13.62A7.2 7.2 0 0 1 18.11 15.82L19.69 17.58L17.58 19.69L15.82 18.11A7.2 7.2 0 0 1 13.62 19.02L13.49 21.38L10.51 21.38L10.38 19.02A7.2 7.2 0 0 1 8.18 18.11L6.42 19.69L4.31 17.58L5.89 15.82A7.2 7.2 0 0 1 4.98 13.62L2.62 13.49L2.62 10.51L4.98 10.38A7.2 7.2 0 0 1 5.89 8.18L4.31 6.42L6.42 4.31L8.18 5.89A7.2 7.2 0 0 1 10.38 4.98zM9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
};
