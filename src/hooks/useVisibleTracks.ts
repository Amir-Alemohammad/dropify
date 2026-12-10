import { useMemo } from "react";

import { SortPolicy } from "../services/library/SortPolicy";
import { VisibleTracks } from "../services/library/VisibleTracks";
import { useUiStore } from "../state/useUiStore";
import type { Track } from "../types/generated/Track";
import type { TrackViewId } from "../types/view";
import { useLibraryTracks } from "./useLibraryTracks";
import { useOpenPlaylist } from "./useOpenPlaylist";

const visibleTracks = new VisibleTracks();

/** Filtered, searched and sorted tracks of a view; recomputed only when the library, view, sort or search changes. */
export function useVisibleTracks(view: TrackViewId): Track[] {
  const library = useLibraryTracks();
  const artist = useUiStore((state) => state.artist);
  const query = useUiStore((state) => state.query);
  const playlistTrackIds = useOpenPlaylist()?.track_ids;
  const storedSort = useUiStore((state) => state.sorts[view]);
  const sort = SortPolicy.effectiveFor(view, storedSort);
  return useMemo(
    () => visibleTracks.compute(library, view, { artist, playlistTrackIds }, sort, query),
    [library, view, artist, playlistTrackIds, sort, query],
  );
}
