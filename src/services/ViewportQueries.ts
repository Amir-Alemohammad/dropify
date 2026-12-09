import { NARROW_WINDOW_QUERY, QUEUE_OVERLAY_QUERY } from "../constants/layout";
import { MediaQueryWatch } from "./MediaQueryWatch";

/** The window-width breakpoints the layout reacts to in code (the CSS has its own copies). */
export class ViewportQueries {
  /** Narrow enough for the queue drawer to overlay the list (FR-001-8). */
  static readonly overlay = new MediaQueryWatch(QUEUE_OVERLAY_QUERY);
  /** Narrow enough for the sidebar folder box to be hidden (FR-001-8). */
  static readonly narrow = new MediaQueryWatch(NARROW_WINDOW_QUERY);
}
