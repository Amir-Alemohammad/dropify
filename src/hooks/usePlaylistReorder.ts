import { useEffect, useRef, useState } from "react";

import { PLAYLIST_LABELS } from "../constants/labels";
import { MenuActionRunner } from "../services/library/MenuActionRunner";
import { PlaylistService } from "../services/PlaylistService";
import type { PendingFocus, PlaylistReorderOptions } from "../types/playlist";
import type { RowReorderBinding } from "../types/queue";
import { useRowReorder } from "./useRowReorder";

/**
 * Reordering of a playlist's rows: a move becomes `move_in_playlist` with present-track indexes.
 * Focus follows the moved entry once the new order has arrived, even when the same track sits beside it.
 */
export function usePlaylistReorder({
  playlistId,
  order,
  listRef,
  activate,
}: PlaylistReorderOptions): RowReorderBinding {
  const [moving, setMoving] = useState(false);
  const pendingFocus = useRef<PendingFocus | null>(null);

  async function applyMove(from: number, to: number): Promise<void> {
    const row = listRef.current?.querySelector(`[data-row-index="${from}"]`);
    pendingFocus.current = { index: to, takeFocus: row?.contains(document.activeElement) ?? false };
    setMoving(true);
    try {
      const moved = await MenuActionRunner.run(() =>
        PlaylistService.moveItem(playlistId, from, to),
      );
      // A refused move changes nothing, so there is no new order to move focus for.
      if (!moved) {
        pendingFocus.current = null;
      }
    } finally {
      setMoving(false);
    }
  }

  useEffect(() => {
    const pending = pendingFocus.current;
    if (pending) {
      pendingFocus.current = null;
      activate(pending.index, pending.takeFocus);
    }
  }, [order, activate]);

  return useRowReorder({
    listRef,
    count: order.length,
    busy: moving,
    onMove: (from, to) => void applyMove(from, to),
    describeMove: (from, to) => PLAYLIST_LABELS.trackMoved(from, to, order.length),
  });
}
