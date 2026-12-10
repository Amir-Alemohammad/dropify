import type { TrackId } from "../types/generated/TrackId";
import type { LibraryData } from "../types/library";

/**
 * Watches which tracks the library lists, to tell a change that adds or removes tracks
 * (which moves them in or out of playlists, R90) from a like or tag edit on a known track.
 * The first snapshot only seeds it: until the library has a folder it has not loaded.
 */
export class LibraryPresence {
  private known: Set<TrackId> | null = null;

  /** Records the library's tracks; true when they gained or lost a track since the last call. */
  observe(library: Pick<LibraryData, "order" | "folder">): boolean {
    const current = new Set(library.order);
    const previous = this.known;
    if (library.folder === null) {
      return false;
    }
    this.known = current;
    return previous !== null && !this.sameIds(previous, current);
  }

  private sameIds(a: ReadonlySet<TrackId>, b: ReadonlySet<TrackId>): boolean {
    return a.size === b.size && [...a].every((id) => b.has(id));
  }
}
