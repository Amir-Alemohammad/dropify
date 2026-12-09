import { usePlayerStore } from "../state/usePlayerStore";
import type { PlayContext } from "../types/generated/PlayContext";
import type { TrackId } from "../types/generated/TrackId";

/** A number in [0, 1); injected so tests choose the "random" row. */
export type RandomSource = () => number;

/** Starts playback from a view's frozen context (FR-006-2, FR-006-5). */
export class ViewPlayback {
  /** Clicking the playing track pauses or resumes it; any other track starts in the context. */
  static clickTrack(context: PlayContext, id: TrackId): Promise<void> {
    const player = usePlayerStore.getState();
    return player.player.current === id ? player.togglePlay() : player.playContext(context, id);
  }

  static playFromFirst(context: PlayContext): Promise<void> {
    const [first] = context.track_ids;
    return usePlayerStore.getState().playContext(context, first);
  }

  /** Turns shuffle on and starts from a random row of the view's order (FR-006-2). */
  static async shuffle(context: PlayContext, random: RandomSource = Math.random): Promise<void> {
    await usePlayerStore.getState().setShuffle(true);
    const start = context.track_ids[Math.floor(random() * context.track_ids.length)];
    await usePlayerStore.getState().playContext(context, start);
  }
}
