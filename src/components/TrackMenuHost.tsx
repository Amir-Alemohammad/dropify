import { useMemo, useState } from "react";

import { CONTEXT_MENU_LABELS } from "../constants/labels";
import { useOpenPlaylist } from "../hooks/useOpenPlaylist";
import { LibraryService } from "../services/LibraryService";
import { LikeAction } from "../services/library/LikeAction";
import { MenuActionRunner } from "../services/library/MenuActionRunner";
import { PlaylistMenuActions } from "../services/library/PlaylistMenuActions";
import { TrackMenuItems } from "../services/library/TrackMenuItems";
import { PlayerService } from "../services/PlayerService";
import { useLibraryStore } from "../state/useLibraryStore";
import { useTrackDialogStore } from "../state/useTrackDialogStore";
import { useUiStore } from "../state/useUiStore";
import type {
  OpenPlaylist,
  TrackMenuHandlers,
  TrackMenuHostProps,
  TrackMenuRequest,
} from "../types/menu";
import { ContextMenu } from "./ContextMenu";
import { PlaylistPickerMenu } from "./PlaylistPickerMenu";

/**
 * The track menu. Always mounted; `menu` says whether it is open. Its dialogs live in `TrackDialogHost`;
 * Add to playlist swaps the menu for the playlist picker, in the same place.
 */
export function TrackMenuHost({ menu, onClose }: TrackMenuHostProps) {
  const liked = useLibraryStore((state) =>
    menu?.ids.length === 1 ? (state.tracksById[menu.ids[0]]?.liked ?? false) : null,
  );
  const openPlaylist = useOpenPlaylist();
  const inPlaylist = useMemo<OpenPlaylist | null>(
    () =>
      openPlaylist
        ? {
            id: openPlaylist.id,
            trackIds: openPlaylist.track_ids,
            anchorOccurrence: menu?.anchorOccurrence ?? 0,
          }
        : null,
    [openPlaylist, menu?.anchorOccurrence],
  );
  /** The menu the picker was opened from; a different (or no) menu shows the menu itself. */
  const [pickerFor, setPickerFor] = useState<TrackMenuRequest | null>(null);
  const handlers = useMemo<TrackMenuHandlers>(
    () => ({
      playNext: (ids) => void MenuActionRunner.run(() => PlayerService.playNext(ids)),
      enqueue: (ids) => void MenuActionRunner.run(() => PlayerService.enqueue(ids)),
      edit: (id) => useTrackDialogStore.getState().openEdit(id),
      showInFolder: (id) => void MenuActionRunner.run(() => LibraryService.showInFolder(id)),
      properties: (id) => useTrackDialogStore.getState().openProperties(id),
      openArtist: (artist) => useUiStore.getState().openArtist(artist),
      toggleLike: (id) => void LikeAction.toggle(id),
      addToPlaylist: () => setPickerFor(menu),
      removeFromPlaylist: (playlistId, indexes) =>
        void PlaylistMenuActions.remove(playlistId, indexes),
    }),
    [menu],
  );

  return (
    <>
      {menu && pickerFor === menu && (
        <PlaylistPickerMenu ids={menu.ids} origin={menu.origin} onClose={onClose} />
      )}
      {menu && pickerFor !== menu && (
        <ContextMenu
          label={CONTEXT_MENU_LABELS.menu}
          items={TrackMenuItems.build(
            menu.ids,
            handlers,
            menu.ids.length === 1 ? menu.anchorArtist : null,
            liked,
            inPlaylist,
          )}
          origin={menu.origin}
          onClose={onClose}
        />
      )}
    </>
  );
}
