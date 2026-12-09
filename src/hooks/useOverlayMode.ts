import { useSyncExternalStore } from "react";

import { OverlayQuery } from "../services/OverlayQuery";

/** True while the window is narrow enough that the queue drawer overlays the list. */
export function useOverlayMode(): boolean {
  return useSyncExternalStore(OverlayQuery.subscribe, OverlayQuery.matches);
}
