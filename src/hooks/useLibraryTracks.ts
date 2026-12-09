import { useMemo } from "react";

import { LibrarySelectors } from "../state/librarySelectors";
import { useLibraryStore } from "../state/useLibraryStore";
import type { Track } from "../types/generated/Track";

/** The library in display order; the array keeps its reference until a track is added, changed or removed. */
export function useLibraryTracks(): Track[] {
  const tracksById = useLibraryStore((state) => state.tracksById);
  const order = useLibraryStore((state) => state.order);
  return useMemo(() => LibrarySelectors.orderedTracks({ tracksById, order }), [tracksById, order]);
}
