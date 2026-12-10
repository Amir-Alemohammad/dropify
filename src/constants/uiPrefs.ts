/**
 * The most often the remembered view, sorts and scroll positions are written (FR-006-17).
 * Short, because a quit ends the app at once and only what was already sent is kept.
 */
export const UI_PREFS_SAVE_INTERVAL_MS = 300;

/** How long a list must stand still before its scroll position is remembered. */
export const SCROLL_SETTLE_MS = 200;
