import { useUiStore } from "../../state/useUiStore";
import type { ContextKind } from "../../types/generated/ContextKind";
import type { Track } from "../../types/generated/Track";
import type { TrackId } from "../../types/generated/TrackId";
import type { UiState } from "../../types/layout";
import type { TrackViewId } from "../../types/view";

const NAMED_VIEWS: Record<"All" | "Recent" | "Liked" | "NeedsTags", TrackViewId> = {
  All: "all",
  Recent: "recent",
  Liked: "liked",
  NeedsTags: "needsTags",
};

/** Player bar navigation (ruling R70): the playing track's source view, or its artist's view. */
export class PlayingSourceNavigator {
  /**
   * Opens the view the playing context came from and scrolls to the playing row. A context
   * this window did not start (`null`) opens All tracks; playlist contexts wait for spec 007.
   */
  static openSource(source: ContextKind | null, trackId: TrackId): void {
    const ui = useUiStore.getState();
    if (!PlayingSourceNavigator.show(ui, source)) {
      return;
    }
    ui.revealTrack(trackId);
  }

  /** Opens the artist view for the track's artist; the view matches by normalized name. */
  static openArtist(track: Track): void {
    const artist = track.artist?.trim();
    if (artist) {
      useUiStore.getState().openArtist(artist);
    }
  }

  /** False when there is no view for this source yet. */
  private static show(ui: UiState, source: ContextKind | null): boolean {
    if (source === null || typeof source === "string") {
      ui.showView(NAMED_VIEWS[source ?? "All"]);
    } else if ("Artist" in source) {
      ui.openArtist(source.Artist.name);
    } else if ("Search" in source) {
      ui.showView("all");
      ui.setQuery(source.Search.query);
    } else {
      return false;
    }
    return true;
  }
}
