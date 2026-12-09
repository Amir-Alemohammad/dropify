import { useMemo } from "react";

import { CONTEXT_MENU_LABELS } from "../constants/labels";
import { LibraryService } from "../services/LibraryService";
import { LikeAction } from "../services/library/LikeAction";
import { MenuActionRunner } from "../services/library/MenuActionRunner";
import { TrackMenuItems } from "../services/library/TrackMenuItems";
import { PlayerService } from "../services/PlayerService";
import { useLibraryStore } from "../state/useLibraryStore";
import { useTrackDialogStore } from "../state/useTrackDialogStore";
import { useUiStore } from "../state/useUiStore";
import type { TrackMenuHandlers, TrackMenuHostProps } from "../types/menu";
import { ContextMenu } from "./ContextMenu";

/** The track menu. Always mounted; `menu` says whether it is open. Its dialogs live in `TrackDialogHost`. */
export function TrackMenuHost({ menu, onClose }: TrackMenuHostProps) {
  const liked = useLibraryStore((state) =>
    menu?.ids.length === 1 ? (state.tracksById[menu.ids[0]]?.liked ?? false) : null,
  );
  const handlers = useMemo<TrackMenuHandlers>(
    () => ({
      playNext: (ids) => void MenuActionRunner.run(() => PlayerService.playNext(ids)),
      enqueue: (ids) => void MenuActionRunner.run(() => PlayerService.enqueue(ids)),
      edit: (id) => useTrackDialogStore.getState().openEdit(id),
      showInFolder: (id) => void MenuActionRunner.run(() => LibraryService.showInFolder(id)),
      properties: (id) => useTrackDialogStore.getState().openProperties(id),
      openArtist: (artist) => useUiStore.getState().openArtist(artist),
      toggleLike: (id) => void LikeAction.toggle(id),
    }),
    [],
  );

  return (
    <>
      {menu && (
        <ContextMenu
          label={CONTEXT_MENU_LABELS.menu}
          items={TrackMenuItems.build(
            menu.ids,
            handlers,
            menu.ids.length === 1 ? menu.anchorArtist : null,
            liked,
          )}
          origin={menu.origin}
          onClose={onClose}
        />
      )}
    </>
  );
}
