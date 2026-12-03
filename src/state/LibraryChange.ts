import type { LibraryChanged } from "../types/generated/LibraryChanged";
import type { Track } from "../types/generated/Track";
import type { LibraryData } from "../types/library";

/** Applies a `library:changed` payload to the track collections: add or replace, then remove. */
export class LibraryChange {
  static apply(
    state: Pick<LibraryData, "tracksById" | "order">,
    change: LibraryChanged,
  ): Pick<LibraryData, "tracksById" | "order"> {
    const tracksById = { ...state.tracksById };
    const order = [...state.order];
    for (const track of change.changed) {
      if (!(track.id in tracksById)) {
        order.push(track.id);
      }
      tracksById[track.id] = track;
    }
    const removed = new Set(change.removed);
    for (const id of removed) {
      delete tracksById[id];
    }
    return { tracksById, order: order.filter((id) => !removed.has(id)) };
  }

  static fromTracks(tracks: Track[]): Pick<LibraryData, "tracksById" | "order"> {
    return LibraryChange.apply({ tracksById: {}, order: [] }, { changed: tracks, removed: [] });
  }
}
