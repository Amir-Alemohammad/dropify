import { useLayoutEffect, type RefObject } from "react";

import { SCROLL_SETTLE_MS } from "../constants/uiPrefs";
import { useUiStore } from "../state/useUiStore";
import type { ViewRoute } from "../types/view";

/**
 * Puts a list back where it was left in `view`, then remembers where it is scrolled. Runs after
 * the rows are drawn, so the plain and the virtual list both have their height. The Artist view
 * is skipped: one list shows a different artist each time.
 */
export function useScrollMemory(scrollRef: RefObject<HTMLElement | null>, view: ViewRoute): void {
  useLayoutEffect(() => {
    const list = scrollRef.current;
    if (!list || view === "artist") {
      return;
    }
    list.scrollTop = useUiStore.getState().scrolls[view] ?? 0;

    let timer: number | null = null;
    let latest = list.scrollTop;
    const remember = () => {
      timer = null;
      useUiStore.getState().setScroll(view, latest);
    };
    const onScroll = () => {
      latest = Math.round(list.scrollTop);
      if (timer !== null) {
        window.clearTimeout(timer);
      }
      timer = window.setTimeout(remember, SCROLL_SETTLE_MS);
    };
    list.addEventListener("scroll", onScroll);
    return () => {
      list.removeEventListener("scroll", onScroll);
      if (timer !== null) {
        window.clearTimeout(timer);
        remember();
      }
    };
  }, [scrollRef, view]);
}
