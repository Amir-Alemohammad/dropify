import type { LibraryData } from "../types/library";

/** Derived values the UI reads from the library collections. */
export class LibrarySelectors {
  static needsTagsCount(state: Pick<LibraryData, "tracksById">): number {
    return Object.values(state.tracksById).filter((track) => track.needs_tags).length;
  }

  /** Distinct, non-blank artists, sorted, for the editor's suggestions. */
  static artistNames(state: Pick<LibraryData, "tracksById">): string[] {
    const names = Object.values(state.tracksById).flatMap((track) =>
      track.artist?.trim() ? [track.artist] : [],
    );
    return [...new Set(names)].sort((a, b) => a.localeCompare(b));
  }
}
