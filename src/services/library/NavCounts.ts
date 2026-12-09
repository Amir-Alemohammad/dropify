import type { Track } from "../../types/generated/Track";
import type { NavCountTable } from "../../types/view";
import { ArtistGrouper } from "./ArtistGrouper";
import { ViewFilter } from "./ViewFilter";

/** How many entries each sidebar view has (FR-006-1). */
export class NavCounts {
  constructor(
    private readonly filter = new ViewFilter(),
    private readonly grouper = new ArtistGrouper(),
  ) {}

  compute(library: readonly Track[]): NavCountTable {
    return {
      all: library.length,
      recent: this.filter.apply(library, { id: "recent" }).length,
      artists: this.grouper.group(library).artists.length,
      liked: this.filter.apply(library, { id: "liked" }).length,
      needsTags: this.filter.apply(library, { id: "needsTags" }).length,
    };
  }
}
