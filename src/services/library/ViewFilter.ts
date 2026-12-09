import type { TrackId } from "../../types/generated/TrackId";
import { RECENT_DAYS, SECONDS_PER_DAY } from "../../constants/views";
import type { Track } from "../../types/generated/Track";
import type { Clock, ViewSpec } from "../../types/view";
import { TextNormalizer } from "./TextNormalizer";

/** Picks the tracks a library view shows (FR-006-13 for Recent). */
export class ViewFilter {
  constructor(private readonly clock: Clock = Date.now) {}

  apply(tracks: readonly Track[], view: ViewSpec): Track[] {
    switch (view.id) {
      case "all":
        return [...tracks];
      case "recent":
        return tracks.filter(this.isRecent(this.recentCutoffSeconds()));
      case "liked":
        return tracks.filter((track) => track.liked);
      case "needsTags":
        return tracks.filter((track) => track.needs_tags);
      case "artist":
        return tracks.filter(this.hasArtist(TextNormalizer.normalize(view.artist)));
      case "playlist":
        return tracks.filter(this.isIn(new Set(view.trackIds)));
    }
  }

  private recentCutoffSeconds(): number {
    return this.clock() / 1000 - RECENT_DAYS * SECONDS_PER_DAY;
  }

  private isRecent(cutoff: number) {
    return (track: Track) => track.first_seen_at >= cutoff;
  }

  private hasArtist(key: string) {
    return (track: Track) =>
      track.artist !== null && TextNormalizer.normalize(track.artist) === key;
  }

  private isIn(ids: ReadonlySet<TrackId>) {
    return (track: Track) => ids.has(track.id);
  }
}
