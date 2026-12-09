import { useSyncExternalStore } from "react";

import { NARROW_WINDOW_QUERY } from "../constants/layout";
import { MediaQueryWatch } from "../services/MediaQueryWatch";

const narrowWindow = new MediaQueryWatch(NARROW_WINDOW_QUERY);

/** True while the window is narrow enough that the sidebar folder box is hidden. */
export function useNarrowWindow(): boolean {
  return useSyncExternalStore(narrowWindow.subscribe, narrowWindow.matches);
}
