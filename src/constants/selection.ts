import type { ClickModifiers } from "../types/selection";

/** A click with no modifier: selects just that row. */
export const PLAIN_CLICK: ClickModifiers = { toggle: false, range: false };
