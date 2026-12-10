import { NAMED_CONTEXT_VIEWS } from "../../constants/views";
import { useUiStore } from "../../state/useUiStore";
import type { ContextKind } from "../../types/generated/ContextKind";
import type { Track } from "../../types/generated/Track";
import type { TrackId } from "../../types/generated/TrackId";
import type { UiState } from "../../types/layout";

/** Player bar navigation (ruling R70): the playing track's source view, or its artist's view. */
export class PlayingSourceNavigator {
  /**
   * Opens the view the playing context came from and scrolls to the playing row. A context
   * this window did not start (`null`) opens All tracks.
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
      ui.showView(NAMED_CONTEXT_VIEWS[source ?? "All"]);
    } else if ("Artist" in source) {
      ui.openArtist(source.Artist.name);
    } else if ("Playlist" in source) {
      ui.openPlaylist(source.Playlist.id);
    } else if ("Search" in source) {
      ui.showView("all");
      ui.setQuery(source.Search.query);
    } else {
      return false;
    }
    return true;
  }
}
