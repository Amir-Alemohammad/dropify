import { useRef } from "react";
import { createPortal } from "react-dom";

import { useModalFocus } from "../hooks/useModalFocus";
import type { ModalDialogProps } from "../types/ui";

/**
 * The shell of a modal dialog: backdrop, focus trap, and Escape that stops here instead of
 * reaching the queue drawer. Portalled to <body> so no page stacking context (the list's
 * sticky header, the queue overlay) can cover it.
 */
export function ModalDialog({ labelledBy, onEscape, wide = false, children }: ModalDialogProps) {
  const dialogRef = useRef<HTMLDivElement>(null);
  useModalFocus(dialogRef);

  return createPortal(
    <div className="dialog-backdrop">
      <div
        ref={dialogRef}
        className={wide ? "dialog dialog-wide" : "dialog"}
        role="dialog"
        aria-modal="true"
        aria-labelledby={labelledBy}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.stopPropagation();
            onEscape();
          }
        }}
      >
        {children}
      </div>
    </div>,
    document.body,
  );
}
