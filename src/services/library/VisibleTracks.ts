import type { Track } from "../../types/generated/Track";
import type { SortKey, TrackViewId, ViewSpec, ViewSubject } from "../../types/view";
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
    subject: ViewSubject,
    sort: SortKey,
    query: string,
  ): Track[] {
    const inView = this.filter.apply(library, VisibleTracks.specOf(view, subject));
    const found = TrackSearch.forLibrary(library).filter(inView, query);
    return this.sorter.sort(found, sort);
  }

  private static specOf(view: TrackViewId, subject: ViewSubject): ViewSpec {
    switch (view) {
      case "artist":
        return { id: "artist", artist: subject.artist ?? "" };
      case "playlist":
        return { id: "playlist", trackIds: subject.playlistTrackIds ?? [] };
      default:
        return { id: view };
    }
  }
}
