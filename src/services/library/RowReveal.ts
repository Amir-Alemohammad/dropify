import { TRACK_ROW_HEIGHT } from "../../constants/trackList";

/** Works out where to scroll so one row sits in the middle of the list (fixed row height). */
export class RowReveal {
  /** `margin` is the space above the first row inside the scroll area; the result is never negative. */
  static scrollTop(index: number, margin: number, viewportHeight: number): number {
    const rowTop = margin + index * TRACK_ROW_HEIGHT;
    return Math.max(0, Math.round(rowTop - (viewportHeight - TRACK_ROW_HEIGHT) / 2));
  }
}
