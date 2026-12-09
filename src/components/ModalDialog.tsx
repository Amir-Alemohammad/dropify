import { useRef } from "react";

import { useModalFocus } from "../hooks/useModalFocus";
import type { ModalDialogProps } from "../types/ui";

/** The shell of a modal dialog: backdrop, focus trap, and Escape that stops here instead of reaching the queue drawer. */
export function ModalDialog({ labelledBy, onEscape, children }: ModalDialogProps) {
  const dialogRef = useRef<HTMLDivElement>(null);
  useModalFocus(dialogRef);

  return (
    <div className="dialog-backdrop">
      <div
        ref={dialogRef}
        className="dialog"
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
    </div>
  );
}
