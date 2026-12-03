import { useEffect } from "react";

import { TOAST_DURATION_MS } from "../constants/library";
import { useUiStore } from "../state/useUiStore";

/** Short status message that dismisses itself. */
export function Toast() {
  const toast = useUiStore((state) => state.toast);
  const clearToast = useUiStore((state) => state.clearToast);

  useEffect(() => {
    if (toast === null) {
      return;
    }
    const timer = setTimeout(clearToast, TOAST_DURATION_MS);
    return () => clearTimeout(timer);
  }, [toast, clearToast]);

  return toast === null ? null : (
    <div className="toast" role="status">
      {toast}
    </div>
  );
}
