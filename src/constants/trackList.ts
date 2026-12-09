import type { IconName } from "../types/ui";
import type { HeadColumn } from "../types/trackList";
import type { ViewRoute } from "../types/view";
import { TRACK_LIST_LABELS } from "./labels";

/** Fixed row height in px (40 px cover plus padding); the virtual list positions rows with it. */
export const TRACK_ROW_HEIGHT = 52;

/** Rows drawn beyond the visible window so scrolling never shows a gap. */
export const VIRTUAL_OVERSCAN = 8;

/** Used before the list has been measured, so the first render already has a window. */
export const VIRTUAL_INITIAL_RECT = { width: 800, height: 600 } as const;

export const ADDED_DATE_FORMAT: Intl.DateTimeFormatOptions = {
  day: "numeric",
  month: "short",
  year: "numeric",
};

/** Views whose empty state shows an icon above its text. */
export const EMPTY_ICONS: Partial<Record<ViewRoute, IconName>> = {
  liked: "heart",
  needsTags: "tag",
};

/** The interface is English (FR-006-18), so dates are too, whatever the OS locale. */
export const ADDED_DATE_LOCALE = "en-GB";

/** The search box in the view header. */
export const SEARCH_INPUT_SELECTOR = 'input[type="search"]';
/** A list row (role option) and the ⋯ button inside it. */
export const ROW_SELECTOR = '[role="option"]';
export const ROW_MORE_SELECTOR = ".more";
/** The one row that Tab reaches in the list (roving tabindex). */
export const TABBABLE_ROW_SELECTOR = `${ROW_SELECTOR}[tabindex="0"]`;

/**
 * The column headers that sort the list (FR-006-8, R85). `ariaSort` is the direction that
 * choosing the sort gives: title and artist run A to Z, added and time put the largest first.
 */
export const HEAD_COLUMNS: readonly HeadColumn[] = [
  { sort: "title", label: TRACK_LIST_LABELS.title, ariaSort: "ascending" },
  { sort: "artist", label: TRACK_LIST_LABELS.artist, ariaSort: "ascending" },
  { sort: "added", label: TRACK_LIST_LABELS.added, ariaSort: "descending", className: "t-date" },
  {
    sort: "duration",
    label: TRACK_LIST_LABELS.duration,
    ariaSort: "descending",
    className: "t-dur",
  },
];
