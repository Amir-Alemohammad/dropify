import {
  type KeyboardEvent,
  type RefCallback,
  useCallback,
  useEffect,
  useRef,
  useState,
} from "react";

import { RowStep } from "../services/library/RowStep";

/**
 * Roving tabindex over the rows: one row is tabbable, Up and Down move to the previous or next.
 * Rows are told apart by key, not track id, so a track listed twice has two rows with one tab stop.
 */
export function useRowNavigation(keys: readonly string[]) {
  const [activeKey, setActiveKey] = useState<string | null>(null);
  const [scrollTarget, setScrollTarget] = useState<number | null>(null);
  /** Counts requests to focus the row at an index, which may already be the tab stop. */
  const [focusRequest, setFocusRequest] = useState(0);
  const wantsFocus = useRef(false);
  const tabbableRow = useRef<HTMLDivElement | null>(null);

  const tabbableKey =
    activeKey !== null && keys.includes(activeKey) ? activeKey : (keys[0] ?? null);
  const activeIndex = tabbableKey === null ? 0 : keys.indexOf(tabbableKey);

  /** Given to the roving row; focuses it once a keyboard move has drawn it. */
  const focusRef: RefCallback<HTMLDivElement> = useCallback((row) => {
    tabbableRow.current = row;
    if (row && wantsFocus.current) {
      wantsFocus.current = false;
      row.focus();
    }
  }, []);

  // The roving row did not change, so `focusRef` was not called again: focus it here.
  useEffect(() => {
    if (focusRequest > 0 && wantsFocus.current) {
      wantsFocus.current = false;
      tabbableRow.current?.focus();
    }
  }, [focusRequest]);

  const onFocusRow = useCallback(
    (index: number) => {
      wantsFocus.current = false;
      setActiveKey(keys[index]);
    },
    [keys],
  );

  /** Makes the row at `index` the tab stop, and gives it focus when `takeFocus` (after a reorder moved it). */
  const activate = useCallback(
    (index: number, takeFocus: boolean) => {
      wantsFocus.current = takeFocus;
      setActiveKey(keys[index]);
      setFocusRequest((request) => request + 1);
    },
    [keys],
  );

  const onKeyDown = useCallback(
    (event: KeyboardEvent<HTMLElement>) => {
      const step = RowStep.of(event);
      if (step === 0 || !event.currentTarget.contains(event.target as Node)) {
        return;
      }
      event.preventDefault();
      const nextIndex = Math.min(keys.length - 1, Math.max(0, activeIndex + step));
      if (keys[nextIndex] !== undefined) {
        wantsFocus.current = true;
        setActiveKey(keys[nextIndex]);
        setScrollTarget(nextIndex);
      }
    },
    [keys, activeIndex],
  );

  return { tabbableKey, activeIndex, scrollTarget, focusRef, onFocusRow, activate, onKeyDown };
}
