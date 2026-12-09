import { useSyncExternalStore } from "react";

import { ViewportQueries } from "../services/ViewportQueries";

/** True while the window is narrow enough that the sidebar folder box is hidden. */
export function useNarrowWindow(): boolean {
  return useSyncExternalStore(ViewportQueries.narrow.subscribe, ViewportQueries.narrow.matches);
}
