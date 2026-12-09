import { QUEUE_LABELS } from "../constants/labels";

/** Wording the queue drawer builds from the player state. */
export class QueueText {
  /** "Then, from <label>", with "(shuffled)" when shuffle is on. */
  static thenHeading(contextLabel: string | null, shuffle: boolean): string {
    const parts = [contextLabel ? `${QUEUE_LABELS.thenFrom} ${contextLabel}` : QUEUE_LABELS.then];
    if (shuffle) {
      parts.push(QUEUE_LABELS.shuffled);
    }
    return parts.join(" ");
  }
}
