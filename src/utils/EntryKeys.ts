import type { TrackId } from "../types/generated/TrackId";

/** Stable React keys for a list that may hold the same track twice: the id plus which occurrence it is. */
export class EntryKeys {
  static forIds(ids: TrackId[]): string[] {
    const seen = new Map<TrackId, number>();
    return ids.map((id) => {
      const occurrence = seen.get(id) ?? 0;
      seen.set(id, occurrence + 1);
      return `${id}#${occurrence}`;
    });
  }
}
