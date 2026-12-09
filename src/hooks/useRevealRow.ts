import { type RefObject, useEffect } from "react";

import { RowReveal } from "../services/library/RowReveal";
import { ScrollMargin } from "../services/library/ScrollMargin";
import { useUiStore } from "../state/useUiStore";
import type { TrackId } from "../types/generated/TrackId";

/**
 * Handles the player bar's request to show a row: a plain list scrolls it to the middle here;
 * a virtual list scrolls through its own virtualizer, so the hook only returns the row's index
 * for it. The request is cleared once handled; a track the list lacks is dropped.
 */
export function useRevealRow(
  scrollRef: RefObject<HTMLElement | null>,
  rowsRef: RefObject<HTMLElement | null>,
  order: readonly TrackId[],
  virtual: boolean,
): number | null {
  const revealId = useUiStore((state) => state.revealId);
  const index = revealId === null ? -1 : order.indexOf(revealId);

  useEffect(() => {
    const scroller = scrollRef.current;
    const rows = rowsRef.current;
    if (index >= 0 && !virtual && scroller && rows) {
      const margin = ScrollMargin.measure(scroller, rows);
      scroller.scrollTop = RowReveal.scrollTop(index, margin, scroller.clientHeight);
    }
    if (revealId !== null) {
      useUiStore.getState().clearReveal();
    }
  }, [revealId, index, virtual, scrollRef, rowsRef]);

  return index >= 0 ? index : null;
}
