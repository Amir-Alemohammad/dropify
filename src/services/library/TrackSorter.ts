import { SORT_COLLATOR } from "../../constants/sort";
import type { Track } from "../../types/generated/Track";
import type { SortKey } from "../../types/view";
import { TrackKeys } from "./TrackKeys";

/** Orders tracks by a sort key; text keys come from the per-track cache, number keys need no text. */
export class TrackSorter {
  sort(tracks: readonly Track[], key: SortKey): Track[] {
    return [...tracks].sort(this.comparatorFor(key));
  }

  private comparatorFor(key: SortKey): (a: Track, b: Track) => number {
    switch (key) {
      case "added":
        return (a, b) => b.first_seen_at - a.first_seen_at;
      case "title":
        return this.compareTitles;
      case "artist":
        return (a, b) => this.compareArtists(a, b) || this.compareTitles(a, b);
      case "duration":
        return (a, b) => b.duration_ms - a.duration_ms;
      case "playCount":
        return (a, b) => b.play_count - a.play_count;
      case "position":
        // The view hands the tracks over in playlist order; a stable sort keeps it.
        return () => 0;
      case "liked":
        return (a, b) => (b.liked_at ?? 0) - (a.liked_at ?? 0);
    }
  }

  private readonly compareTitles = (a: Track, b: Track): number =>
    SORT_COLLATOR.compare(TrackKeys.title(a), TrackKeys.title(b));

  private compareArtists(a: Track, b: Track): number {
    const [first, second] = [TrackKeys.artist(a), TrackKeys.artist(b)];
    if (first === "" || second === "") {
      return Number(first === "") - Number(second === "");
    }
    return SORT_COLLATOR.compare(first, second);
  }
}
