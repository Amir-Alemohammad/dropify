import { type KeyboardEvent, type RefCallback, useCallback, useRef, useState } from "react";

import { RowStep } from "../services/library/RowStep";
import type { TrackId } from "../types/generated/TrackId";

/** Roving tabindex over the rows: one row is tabbable, Up and Down move to the previous or next. */
export function useRowNavigation(order: readonly TrackId[]) {
  const [activeId, setActiveId] = useState<TrackId | null>(null);
  const [scrollTarget, setScrollTarget] = useState<number | null>(null);
  const wantsFocus = useRef(false);

  const tabbableId = activeId !== null && order.includes(activeId) ? activeId : (order[0] ?? null);
  const activeIndex = tabbableId === null ? 0 : order.indexOf(tabbableId);

  /** Given to the roving row; focuses it once a keyboard move has drawn it. */
  const focusRef: RefCallback<HTMLDivElement> = useCallback((row) => {
    if (row && wantsFocus.current) {
      wantsFocus.current = false;
      row.focus();
    }
  }, []);

  const onFocusRow = useCallback((id: TrackId) => {
    wantsFocus.current = false;
    setActiveId(id);
  }, []);

  const onKeyDown = useCallback(
    (event: KeyboardEvent<HTMLElement>) => {
      const step = RowStep.of(event);
      if (step === 0 || !event.currentTarget.contains(event.target as Node)) {
        return;
      }
      event.preventDefault();
      const nextIndex = Math.min(order.length - 1, Math.max(0, activeIndex + step));
      if (order[nextIndex] !== undefined) {
        wantsFocus.current = true;
        setActiveId(order[nextIndex]);
        setScrollTarget(nextIndex);
      }
    },
    [order, activeIndex],
  );

  return { tabbableId, activeIndex, scrollTarget, focusRef, onFocusRow, onKeyDown };
}
