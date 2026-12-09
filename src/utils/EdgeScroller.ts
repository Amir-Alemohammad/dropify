import { AUTOSCROLL_EDGE_PX, AUTOSCROLL_STEP_PX } from "../constants/reorder";

/** Scrolls the list a dragged row sits in when the pointer nears its top or bottom edge. */
export class EdgeScroller {
  static nudge(list: HTMLElement | null, clientY: number): void {
    const scroller = EdgeScroller.scrollParent(list);
    if (!scroller) {
      return;
    }
    const { top, bottom } = scroller.getBoundingClientRect();
    if (clientY < top + AUTOSCROLL_EDGE_PX) {
      scroller.scrollTop -= AUTOSCROLL_STEP_PX;
    } else if (clientY > bottom - AUTOSCROLL_EDGE_PX) {
      scroller.scrollTop += AUTOSCROLL_STEP_PX;
    }
  }

  /** The closest ancestor that scrolls vertically. */
  private static scrollParent(element: HTMLElement | null): HTMLElement | null {
    let parent = element?.parentElement ?? null;
    while (parent && !/auto|scroll/.test(getComputedStyle(parent).overflowY)) {
      parent = parent.parentElement;
    }
    return parent;
  }
}
