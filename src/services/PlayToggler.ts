import { PLAYER_LABELS } from "../constants/labels";
import { useLibraryStore } from "../state/useLibraryStore";
import { usePlayerStore } from "../state/usePlayerStore";

/** Play/pause; with nothing loaded it starts the whole library from the top of its current order (FR-008-2). */
export class PlayToggler {
  static toggle(): void {
    const player = usePlayerStore.getState();
    if (player.player.current !== null) {
      void player.togglePlay();
      return;
    }
    const { order } = useLibraryStore.getState();
    if (order.length > 0) {
      void player.playContext(
        { kind: "All", label: PLAYER_LABELS.allTracks, track_ids: order },
        order[0],
      );
    }
  }
}
