import { QUEUE_OVERLAY_QUERY } from "../constants/layout";

/** Whether the window is narrow enough for the queue drawer to overlay the list (FR-001-8). */
export class OverlayQuery {
  static matches(): boolean {
    return (
      typeof window.matchMedia === "function" && window.matchMedia(QUEUE_OVERLAY_QUERY).matches
    );
  }

  /** Calls `onChange` when the window crosses the breakpoint; returns the unsubscribe function. */
  static subscribe(onChange: () => void): () => void {
    if (typeof window.matchMedia !== "function") {
      return () => {};
    }
    const query = window.matchMedia(QUEUE_OVERLAY_QUERY);
    query.addEventListener("change", onChange);
    return () => query.removeEventListener("change", onChange);
  }
}
