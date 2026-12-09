import type { Track } from "../../types/generated/Track";
import type { SortKey, TrackViewId, ViewSpec } from "../../types/view";
import { TrackSearch } from "./TrackSearch";
import { TrackSorter } from "./TrackSorter";
import { ViewFilter } from "./ViewFilter";

/** The tracks a view shows right now: its filter, then the search, then the sort. */
export class VisibleTracks {
  constructor(
    private readonly filter = new ViewFilter(),
    private readonly sorter = new TrackSorter(),
  ) {}

  /** `library` should keep its array reference between calls, so the search index is reused. */
  compute(
    library: readonly Track[],
    view: TrackViewId,
    artist: string | null,
    sort: SortKey,
    query: string,
  ): Track[] {
    const inView = this.filter.apply(library, VisibleTracks.specOf(view, artist));
    const found = TrackSearch.forLibrary(library).filter(inView, query);
    return this.sorter.sort(found, sort);
  }

  private static specOf(view: TrackViewId, artist: string | null): ViewSpec {
    return view === "artist" ? { id: "artist", artist: artist ?? "" } : { id: view };
  }
}
