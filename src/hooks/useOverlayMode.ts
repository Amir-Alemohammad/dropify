import { useSyncExternalStore } from "react";

import { ViewportQueries } from "../services/ViewportQueries";

/** True while the window is narrow enough that the queue drawer overlays the list. */
export function useOverlayMode(): boolean {
  return useSyncExternalStore(ViewportQueries.overlay.subscribe, ViewportQueries.overlay.matches);
}
