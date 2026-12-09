import { SORT_COLLATOR } from "../../constants/sort";
import type { Track } from "../../types/generated/Track";
import type { SortKey } from "../../types/view";
import { TextNormalizer } from "./TextNormalizer";

interface Keyed {
  track: Track;
  title: string;
  /** Empty when the track has no artist. */
  artist: string;
}

/** Orders tracks by a sort key; normalized text keys are computed once per call. */
export class TrackSorter {
  sort(tracks: readonly Track[], key: SortKey): Track[] {
    const keyed = tracks.map(TrackSorter.toKeyed);
    return keyed.sort((a, b) => this.compare(a, b, key)).map((entry) => entry.track);
  }

  private static toKeyed(track: Track): Keyed {
    return {
      track,
      title: TextNormalizer.normalize(track.title ?? track.file_name),
      artist: TextNormalizer.normalize(track.artist ?? ""),
    };
  }

  private compare(a: Keyed, b: Keyed, key: SortKey): number {
    switch (key) {
      case "added":
        return b.track.first_seen_at - a.track.first_seen_at;
      case "title":
        return SORT_COLLATOR.compare(a.title, b.title);
      case "artist":
        return this.compareArtists(a, b) || SORT_COLLATOR.compare(a.title, b.title);
      case "duration":
        return b.track.duration_ms - a.track.duration_ms;
      case "playCount":
        return b.track.play_count - a.track.play_count;
    }
  }

  private compareArtists(a: Keyed, b: Keyed): number {
    if (a.artist === "" || b.artist === "") {
      return Number(a.artist === "") - Number(b.artist === "");
    }
    return SORT_COLLATOR.compare(a.artist, b.artist);
  }
}
