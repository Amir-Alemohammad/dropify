import type { KeyboardEvent } from "react";

/** Which way a key press moves the row focus. */
export class RowStep {
  /** -1 for Up, 1 for Down, 0 for any other key or a modified arrow (Ctrl+Arrow is volume). */
  static of(event: KeyboardEvent): -1 | 0 | 1 {
    if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) {
      return 0;
    }
    if (event.key === "ArrowDown") {
      return 1;
    }
    return event.key === "ArrowUp" ? -1 : 0;
  }
}
