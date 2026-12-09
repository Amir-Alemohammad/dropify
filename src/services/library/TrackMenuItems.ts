import { CONTEXT_MENU_LABELS as LABELS } from "../../constants/labels";
import type { TrackId } from "../../types/generated/TrackId";
import type { MenuItem, OpenPlaylist, TrackMenuHandlers } from "../../types/menu";
import { PlaylistEntryIndexes } from "./PlaylistEntryIndexes";

/** The items of the ⋯ menu (FR-006-6). Several selected tracks get only the items that apply to all. */
export class TrackMenuItems {
  /**
   * `artist` is the single track's artist, if it has one; it is what Go to artist opens.
   * `liked` is the single track's like, and null for several tracks.
   * `playlist` is set only while a playlist view is open; it adds Remove from this playlist.
   */
  static build(
    ids: TrackId[],
    handlers: TrackMenuHandlers,
    artist: string | null,
    liked: boolean | null,
    playlist: OpenPlaylist | null = null,
  ): MenuItem[] {
    const shared = [
      { id: "play-next", label: LABELS.playNext, onSelect: () => handlers.playNext(ids) },
      { id: "enqueue", label: LABELS.addToQueue, onSelect: () => handlers.enqueue(ids) },
    ];
    const playlistItems = TrackMenuItems.playlistItems(ids, handlers, playlist);
    if (ids.length !== 1) {
      return [...shared, ...playlistItems];
    }
    const [id] = ids;
    const goToArtist: MenuItem[] = artist
      ? [{ id: "artist", label: LABELS.goToArtist, onSelect: () => handlers.openArtist(artist) }]
      : [];
    return [
      ...shared,
      { id: "edit", label: LABELS.editTags, onSelect: () => handlers.edit(id) },
      {
        id: "like",
        label: liked ? LABELS.unlike : LABELS.like,
        onSelect: () => handlers.toggleLike(id),
      },
      ...playlistItems,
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

  private static playlistItems(
    ids: TrackId[],
    handlers: TrackMenuHandlers,
    playlist: OpenPlaylist | null,
  ): MenuItem[] {
    const add: MenuItem = {
      id: "add-to-playlist",
      label: LABELS.addToPlaylist,
      keepOpen: true,
      onSelect: () => handlers.addToPlaylist(),
    };
    if (!playlist) {
      return [add];
    }
    const indexes = PlaylistEntryIndexes.of(playlist.trackIds, ids, playlist.anchorOccurrence);
    return [
      add,
      {
        id: "remove-from-playlist",
        label: LABELS.removeFromPlaylist,
        onSelect: () => handlers.removeFromPlaylist(playlist.id, indexes),
      },
    ];
  }
}
