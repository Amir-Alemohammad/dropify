import { type RefObject, useEffect } from "react";

import { OVERLAY_BACKGROUND_SELECTOR } from "../constants/layout";
import { useModalFocus } from "./useModalFocus";

/**
 * Makes the drawer behave as an overlay: focus moves in and is trapped, the page behind it stops
 * taking focus, Escape closes it from anywhere, and focus returns to the opener on close.
 */
export function useOverlayDrawer(drawer: RefObject<HTMLElement | null>, close: () => void): void {
  // Declared first so the background is live again before focus returns to the opener.
  useEffect(() => {
    const background = Array.from(
      document.querySelectorAll<HTMLElement>(OVERLAY_BACKGROUND_SELECTOR),
    );
    background.forEach((element) => element.setAttribute("inert", ""));
    return () => background.forEach((element) => element.removeAttribute("inert"));
  }, []);

  useModalFocus(drawer);

  useEffect(() => {
    function closeOnEscape(event: KeyboardEvent) {
      if (event.key === "Escape") {
        close();
      }
    }
    document.addEventListener("keydown", closeOnEscape);
    return () => document.removeEventListener("keydown", closeOnEscape);
  }, [close]);
}
