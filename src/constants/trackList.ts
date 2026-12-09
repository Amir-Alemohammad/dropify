import type { IconName } from "../types/ui";
import type { ViewRoute } from "../types/view";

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
/** Anything that marks an open modal dialog. */
export const OPEN_MODAL_SELECTOR = '[aria-modal="true"]';
export const MENU_ITEM_SELECTOR = '[role="menuitem"]';
