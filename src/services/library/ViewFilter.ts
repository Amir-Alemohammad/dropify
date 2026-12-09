import type { TrackId } from "../../types/generated/TrackId";
import { RECENT_DAYS, SECONDS_PER_DAY } from "../../constants/views";
import type { Track } from "../../types/generated/Track";
import type { Clock, ViewSpec } from "../../types/view";
import { TextNormalizer } from "./TextNormalizer";
import { TrackKeys } from "./TrackKeys";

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
        return this.inPlaylistOrder(tracks, view.trackIds);
    }
  }

  private recentCutoffSeconds(): number {
    return this.clock() / 1000 - RECENT_DAYS * SECONDS_PER_DAY;
  }

  private isRecent(cutoff: number) {
    return (track: Track) => track.first_seen_at >= cutoff;
  }

  private hasArtist(key: string) {
    return (track: Track) => key !== "" && track.artist !== null && TrackKeys.artist(track) === key;
  }

  /** Playlists keep their own order, so the result follows `trackIds`, not the library. */
  private inPlaylistOrder(tracks: readonly Track[], trackIds: readonly TrackId[]): Track[] {
    const byId = new Map(tracks.map((track) => [track.id, track]));
    return trackIds.flatMap((id) => byId.get(id) ?? []);
  }
}
