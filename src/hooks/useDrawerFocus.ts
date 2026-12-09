import { type RefObject, useEffect } from "react";

import { QUEUE_OVERLAY_QUERY } from "../constants/layout";

/**
 * While the drawer overlays the list, focus moves into it when it opens and goes back to
 * whatever opened it when it closes. Beside the list focus is left alone.
 */
export function useDrawerFocus(drawer: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const overlay =
      typeof window.matchMedia === "function" && window.matchMedia(QUEUE_OVERLAY_QUERY).matches;
    if (!overlay) {
      return;
    }
    const opener = document.activeElement as HTMLElement | null;
    drawer.current?.querySelector<HTMLElement>("button")?.focus();
    return () => opener?.focus();
  }, [drawer]);
}
