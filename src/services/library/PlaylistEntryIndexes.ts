import type { TrackId } from "../../types/generated/TrackId";

/** Which entries of a playlist a menu action on tracks means; an entry is told apart by its index, not its track id. */
export class PlaylistEntryIndexes {
  /**
   * One track: only the copy the menu was opened on (`anchorOccurrence`, 0 for the first copy).
   * Several tracks: every entry of every selected track. Ascending.
   */
  static of(
    playlistTrackIds: readonly TrackId[],
    ids: readonly TrackId[],
    anchorOccurrence: number,
  ): number[] {
    const selected = new Set(ids);
    const entries = playlistTrackIds.flatMap((id, index) => (selected.has(id) ? [index] : []));
    return selected.size === 1 ? entries.slice(anchorOccurrence, anchorOccurrence + 1) : entries;
  }
}
