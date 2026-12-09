import type { LibraryChanged } from "../types/generated/LibraryChanged";
import type { TrackId } from "../types/generated/TrackId";

/**
 * Remembers which tracks the library has shown, to tell a change that adds or removes tracks
 * (which moves them in or out of playlists, R90) from a like or tag edit on a known track.
 */
export class LibraryPresence {
  private readonly known: Set<TrackId>;

  constructor(initial: Iterable<TrackId>) {
    this.known = new Set(initial);
  }

  /** Records the change; true when it brought in an unknown track or dropped one. */
  absorb(change: LibraryChanged): boolean {
    const added = change.changed.filter((track) => !this.known.has(track.id));
    added.forEach((track) => this.known.add(track.id));
    change.removed.forEach((id) => this.known.delete(id));
    return added.length > 0 || change.removed.length > 0;
  }
}
