import { useEffect } from "react";

import { TOAST_DURATION_MS } from "../constants/library";
import { useUiStore } from "../state/useUiStore";

/** Short status message that dismisses itself. */
export function Toast() {
  const toast = useUiStore((state) => state.toast);
  const toastId = toast?.id ?? null;
  const clearToast = useUiStore((state) => state.clearToast);

  useEffect(() => {
    if (toastId === null) {
      return;
    }
    const timer = setTimeout(clearToast, TOAST_DURATION_MS);
    return () => clearTimeout(timer);
  }, [toastId, clearToast]);

  return toast === null ? null : (
    <div className="toast" role="status">
      {toast.text}
    </div>
  );
}
