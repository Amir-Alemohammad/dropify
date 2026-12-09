import type { ArtistEntry } from "../../types/view";
import { TextNormalizer } from "./TextNormalizer";

/** Narrows the artist cards by the search text; the names are normalized once, not per keystroke. */
export class ArtistFilter {
  private readonly keys: readonly string[];

  constructor(private readonly artists: readonly ArtistEntry[]) {
    this.keys = artists.map((artist) => TextNormalizer.normalize(artist.name));
  }

  filter(query: string): ArtistEntry[] {
    const wanted = TextNormalizer.normalize(query);
    return this.artists.filter((_, index) => this.keys[index].includes(wanted));
  }
}
