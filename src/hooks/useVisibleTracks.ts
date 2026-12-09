import { useMemo } from "react";

import { DEFAULT_SORT } from "../constants/sort";
import { VisibleTracks } from "../services/library/VisibleTracks";
import { useUiStore } from "../state/useUiStore";
import type { Track } from "../types/generated/Track";
import type { TrackViewId } from "../types/view";
import { useLibraryTracks } from "./useLibraryTracks";

const visibleTracks = new VisibleTracks();

/** Filtered, searched and sorted tracks of a view; recomputed only when the library, view, sort or search changes. */
export function useVisibleTracks(view: TrackViewId): Track[] {
  const library = useLibraryTracks();
  const artist = useUiStore((state) => state.artist);
  const query = useUiStore((state) => state.query);
  const sort = useUiStore((state) => state.sorts[view] ?? DEFAULT_SORT);
  return useMemo(
    () => visibleTracks.compute(library, view, artist, sort, query),
    [library, view, artist, sort, query],
  );
}
