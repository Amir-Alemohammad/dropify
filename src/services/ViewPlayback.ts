import { usePlayerStore } from "../state/usePlayerStore";
import type { PlayContext } from "../types/generated/PlayContext";
import type { TrackId } from "../types/generated/TrackId";
import type { RandomSource } from "../types/view";

/** Starts playback from a view's frozen context (FR-006-2, FR-006-5). */
export class ViewPlayback {
  /**
   * Clicking the playing track pauses or resumes it, and its list becomes this view's;
   * any other track starts in the context.
   */
  static clickTrack(context: PlayContext, id: TrackId): Promise<void> {
    const player = usePlayerStore.getState();
    return player.player.current === id
      ? player.togglePlayInContext(context)
      : player.playContext(context, id);
  }

  /** Plays the view in order: an earlier Shuffle must not carry over, so shuffle goes off first. */
  static async playFromFirst(context: PlayContext): Promise<void> {
    const [first] = context.track_ids;
    if (usePlayerStore.getState().player.shuffle) {
      await usePlayerStore.getState().setShuffle(false);
    }
    await usePlayerStore.getState().playContext(context, first);
  }

  /** Turns shuffle on and starts from a random row of the view's order (FR-006-2). */
  static async shuffle(context: PlayContext, random: RandomSource = Math.random): Promise<void> {
    await usePlayerStore.getState().setShuffle(true);
    const start = context.track_ids[Math.floor(random() * context.track_ids.length)];
    await usePlayerStore.getState().playContext(context, start);
  }
}
