import type { Track } from "../../types/generated/Track";
import { TextNormalizer } from "./TextNormalizer";

/**
 * Instant search over pre-normalized text (FR-006-9).
 *
 * Matching rule: every word of the query must appear somewhere in the track's
 * haystack (title, artist, album and raw file name, normalized and joined), in
 * any order. So `namdar sorkh` finds "Sorkh" by "Namdar". Results keep the
 * input order. An empty query returns the input unchanged.
 *
 * Build once per library change; `forLibrary` reuses the instance while the
 * tracks array reference stays the same, so callers can memoise on it.
 */
export class TrackSearch {
  private static readonly cache = new WeakMap<readonly Track[], TrackSearch>();

  private readonly haystacks = new Map<number, string>();

  constructor(library: readonly Track[]) {
    for (const track of library) {
      this.haystacks.set(track.id, TrackSearch.buildHaystack(track));
    }
  }

  static forLibrary(library: readonly Track[]): TrackSearch {
    let search = TrackSearch.cache.get(library);
    if (!search) {
      search = new TrackSearch(library);
      TrackSearch.cache.set(library, search);
    }
    return search;
  }

  /** `tracks` is the view's current list; it may be a subset of the indexed library. */
  filter(tracks: readonly Track[], query: string): Track[] {
    const words = TextNormalizer.normalize(query).split(" ").filter(Boolean);
    if (words.length === 0) return tracks as Track[];
    return tracks.filter((track) => this.matchesAll(this.haystackOf(track), words));
  }

  private matchesAll(haystack: string, words: readonly string[]): boolean {
    return words.every((word) => haystack.includes(word));
  }

  private haystackOf(track: Track): string {
    return this.haystacks.get(track.id) ?? TrackSearch.buildHaystack(track);
  }

  private static buildHaystack(track: Track): string {
    const fields = [track.title, track.artist, track.album, track.file_name];
    return TextNormalizer.normalize(fields.filter(Boolean).join(" "));
  }
}
