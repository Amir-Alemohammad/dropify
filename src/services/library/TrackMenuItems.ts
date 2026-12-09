import { CONTEXT_MENU_LABELS as LABELS, TRACK_ROW_LABELS } from "../../constants/labels";
import type { TrackId } from "../../types/generated/TrackId";
import type { MenuItem, TrackMenuHandlers } from "../../types/menu";

/** The items of the ⋯ menu (FR-006-6). Several selected tracks get only the items that apply to all. */
export class TrackMenuItems {
  /**
   * `artist` is the single track's artist, if it has one; it is what Go to artist opens.
   * `liked` is the single track's like, and null for several tracks.
   */
  static build(
    ids: TrackId[],
    handlers: TrackMenuHandlers,
    artist: string | null,
    liked: boolean | null,
  ): MenuItem[] {
    const shared = [
      { id: "play-next", label: LABELS.playNext, onSelect: () => handlers.playNext(ids) },
      { id: "enqueue", label: LABELS.addToQueue, onSelect: () => handlers.enqueue(ids) },
    ];
    // Spec 007 turns this into the playlist list and "New playlist…".
    const playlist = {
      id: "add-to-playlist",
      label: LABELS.addToPlaylist,
      disabled: true,
      tooltip: TRACK_ROW_LABELS.arrivesWithPlaylists,
      onSelect: () => undefined,
    };
    if (ids.length !== 1) {
      return [...shared, playlist];
    }
    const [id] = ids;
    const goToArtist: MenuItem[] = artist
      ? [{ id: "artist", label: LABELS.goToArtist, onSelect: () => handlers.openArtist(artist) }]
      : [];
    return [
      shared[0],
      shared[1],
      { id: "edit", label: LABELS.editTags, onSelect: () => handlers.edit(id) },
      {
        id: "like",
        label: liked ? LABELS.unlike : LABELS.like,
        onSelect: () => handlers.toggleLike(id),
      },
      playlist,
      ...goToArtist,
      {
        id: "show",
        label: LABELS.showInFolder,
        separatorBefore: true,
        onSelect: () => handlers.showInFolder(id),
      },
      { id: "properties", label: LABELS.properties, onSelect: () => handlers.properties(id) },
    ];
  }
}
