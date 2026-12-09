import { type RefObject, useEffect } from "react";

import { FocusReturn } from "../services/FocusReturn";

const FOCUSABLE =
  'button:not([disabled]), input:not([disabled]), [href], [tabindex]:not([tabindex="-1"])';

/** Moves focus into the dialog, wraps Tab inside it, and returns focus to the opener on unmount (see `FocusReturn` when the opener is gone). */
export function useModalFocus(dialog: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const opener = document.activeElement as HTMLElement | null;
    dialog.current?.querySelector<HTMLElement>(FOCUSABLE)?.focus();
    return () => FocusReturn.to(opener);
  }, [dialog]);

  useEffect(() => {
    const element = dialog.current;
    function wrapTab(event: KeyboardEvent) {
      if (event.key !== "Tab" || !element) {
        return;
      }
      const items = Array.from(element.querySelectorAll<HTMLElement>(FOCUSABLE));
      const edge = event.shiftKey ? items[0] : items[items.length - 1];
      if (document.activeElement === edge || !element.contains(document.activeElement)) {
        event.preventDefault();
        (event.shiftKey ? items[items.length - 1] : items[0])?.focus();
      }
    }
    element?.addEventListener("keydown", wrapTab);
    return () => element?.removeEventListener("keydown", wrapTab);
  }, [dialog]);
}
