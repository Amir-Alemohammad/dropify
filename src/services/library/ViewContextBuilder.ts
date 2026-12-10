import { SEARCH_CONTEXT_LABEL, VIEW_LABELS } from "../../constants/labels";
import type { ContextKind } from "../../types/generated/ContextKind";
import type { Playlist } from "../../types/generated/Playlist";
import type { PlayContext } from "../../types/generated/PlayContext";
import type { Track } from "../../types/generated/Track";
import type { TrackViewId } from "../../types/view";

/** Turns what a view shows into the play context saved when playback starts (spec 005, FR-005-3). */
export class ViewContextBuilder {
  /** Copies the ids, so later sorts or searches of the view cannot change the queue. */
  static build(
    view: TrackViewId,
    artist: string | null,
    query: string,
    tracks: readonly Track[],
    playlist?: Pick<Playlist, "id" | "name">,
  ): PlayContext {
    const searching = query.trim() !== "";
    return {
      kind: searching ? { Search: { query } } : ViewContextBuilder.kindOf(view, artist, playlist),
      label: searching
        ? SEARCH_CONTEXT_LABEL(query)
        : ViewContextBuilder.labelOf(view, artist, playlist),
      track_ids: tracks.map((track) => track.id),
    };
  }

  private static kindOf(
    view: TrackViewId,
    artist: string | null,
    playlist?: Pick<Playlist, "id" | "name">,
  ): ContextKind {
    switch (view) {
      case "all":
        return "All";
      case "recent":
        return "Recent";
      case "liked":
        return "Liked";
      case "needsTags":
        return "NeedsTags";
      case "artist":
        return { Artist: { name: artist ?? "" } };
      case "playlist":
        return { Playlist: { id: playlist?.id ?? 0 } };
    }
  }

  private static labelOf(
    view: TrackViewId,
    artist: string | null,
    playlist?: Pick<Playlist, "id" | "name">,
  ): string {
    switch (view) {
      case "artist":
        return artist ?? "";
      case "playlist":
        return playlist?.name ?? VIEW_LABELS.playlist.title;
      default:
        return VIEW_LABELS[view].title;
    }
  }
}
