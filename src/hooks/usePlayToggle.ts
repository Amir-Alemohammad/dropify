import { PLAYER_LABELS } from "../constants/labels";
import { useLibraryStore } from "../state/useLibraryStore";
import { usePlayerStore } from "../state/usePlayerStore";

/** Play/pause; with nothing loaded it starts the whole library from the top of its current order (FR-008-2). */
export function usePlayToggle(): () => void {
  const hasCurrent = usePlayerStore((state) => state.player.current !== null);
  const togglePlay = usePlayerStore((state) => state.togglePlay);
  const playContext = usePlayerStore((state) => state.playContext);
  const order = useLibraryStore((state) => state.order);

  return () => {
    if (hasCurrent) {
      void togglePlay();
    } else if (order.length > 0) {
      void playContext({ kind: "All", label: PLAYER_LABELS.allTracks, track_ids: order }, order[0]);
    }
  };
}
