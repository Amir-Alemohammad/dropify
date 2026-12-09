import { useLayoutEffect, useRef, type RefObject } from "react";

import { SCROLL_SETTLE_MS } from "../constants/uiPrefs";
import { useLibraryStore } from "../state/useLibraryStore";
import { useUiStore } from "../state/useUiStore";
import type { ViewRoute } from "../types/view";

/**
 * Puts a list back where it was left in `view`, then remembers where it is scrolled.
 *
 * The restore waits for the saved preferences AND the library, so it does not matter which
 * arrives first; it happens once per time the view is shown, and a later library change leaves
 * the scroll alone. A list the user already scrolled is not moved. The Artist view is skipped:
 * one list shows a different artist each time.
 */
export function useScrollMemory(scrollRef: RefObject<HTMLElement | null>, view: ViewRoute): void {
  const prefsLoaded = useUiStore((state) => state.prefsLoaded);
  // The folder status arrives together with the first list of tracks.
  const libraryLoaded = useLibraryStore((state) => state.folder !== null);
  const ready = prefsLoaded && libraryLoaded;
  const restored = useRef(false);
  const userScrolled = useRef(false);

  useLayoutEffect(() => {
    const list = scrollRef.current;
    if (!list || view === "artist") {
      return;
    }
    restored.current = false;
    userScrolled.current = false;

    let timer: number | null = null;
    let latest = Math.round(list.scrollTop);
    const remember = () => {
      timer = null;
      // A search shrinks the list and the browser clamps the position; that is not the user's.
      if (useUiStore.getState().query === "") {
        useUiStore.getState().setScroll(view, latest);
      }
    };
    const onScroll = () => {
      if (!restored.current) {
        userScrolled.current = true;
        return;
      }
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

  useLayoutEffect(() => {
    const list = scrollRef.current;
    if (!list || view === "artist" || !ready || restored.current) {
      return;
    }
    if (!userScrolled.current) {
      list.scrollTop = useUiStore.getState().scrolls[view] ?? 0;
    }
    restored.current = true;
  }, [scrollRef, view, ready]);
}
