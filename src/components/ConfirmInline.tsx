import { type KeyboardEvent, useRef } from "react";

import type { ConfirmInlineProps } from "../types/playlist";

/** A yes/no question asked in place of a system dialog. The safe answer (cancel) has focus; Esc cancels. */
export function ConfirmInline({
  message,
  confirmLabel,
  cancelLabel,
  onConfirm,
  onCancel,
}: ConfirmInlineProps) {
  const confirmRef = useRef<HTMLButtonElement>(null);
  const cancelRef = useRef<HTMLButtonElement>(null);

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    if (event.key === "Escape") {
      event.stopPropagation();
      onCancel();
    } else if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault();
      (event.key === "ArrowLeft" ? confirmRef : cancelRef).current?.focus();
    }
  }

  return (
    <div className="confirm-inline" role="alertdialog" aria-label={message} onKeyDown={onKeyDown}>
      <span className="confirm-inline__text" dir="auto">
        {message}
      </span>
      <button ref={confirmRef} type="button" className="confirm-inline__yes" onClick={onConfirm}>
        {confirmLabel}
      </button>
      <button ref={cancelRef} type="button" autoFocus onClick={onCancel}>
        {cancelLabel}
      </button>
    </div>
  );
}
