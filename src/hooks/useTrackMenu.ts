import { useCallback, useState } from "react";

import { PLAIN_CLICK } from "../constants/selection";
import { useSelectionStore } from "../state/useSelectionStore";
import type { Track } from "../types/generated/Track";
import type { TrackId } from "../types/generated/TrackId";
import type { MenuOrigin, TrackMenuRequest } from "../types/menu";
import { EntryKeys } from "../utils/EntryKeys";

/** The open track menu. A row inside the selection opens it for the whole selection; any other row is selected alone first. */
export function useTrackMenu(order: readonly TrackId[]) {
  const [menu, setMenu] = useState<TrackMenuRequest | null>(null);

  const openMenu = useCallback(
    (track: Track, origin: MenuOrigin, index: number) => {
      const { selection, apply } = useSelectionStore.getState();
      if (!selection.has(track.id)) {
        apply(order, track.id, PLAIN_CLICK);
      }
      const ids = useSelectionStore.getState().selection.inOrder(order);
      setMenu({
        anchorId: track.id,
        anchorArtist: track.artist?.trim() || null,
        anchorOccurrence: EntryKeys.occurrenceAt(order, index),
        ids,
        origin,
      });
    },
    [order],
  );
  const closeMenu = useCallback(() => setMenu(null), []);

  return { menu, openMenu, closeMenu };
}
