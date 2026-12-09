import { useMemo, useState } from "react";

import { CONTEXT_MENU_LABELS } from "../constants/labels";
import { LibraryService } from "../services/LibraryService";
import { MenuActionRunner } from "../services/library/MenuActionRunner";
import { TrackMenuItems } from "../services/library/TrackMenuItems";
import { PlayerService } from "../services/PlayerService";
import { useUiStore } from "../state/useUiStore";
import type { MenuDialog, TrackMenuHandlers, TrackMenuHostProps } from "../types/menu";
import { ContextMenu } from "./ContextMenu";
import { TagEditorDialog } from "./TagEditorDialog";
import { TrackPropertiesDialog } from "./TrackPropertiesDialog";

/** The track menu and the dialogs it opens. Always mounted; `menu` says whether it is open. */
export function TrackMenuHost({ menu, onClose }: TrackMenuHostProps) {
  const [dialog, setDialog] = useState<MenuDialog | null>(null);

  const handlers = useMemo<TrackMenuHandlers>(
    () => ({
      playNext: (ids) => void MenuActionRunner.run(() => PlayerService.playNext(ids)),
      enqueue: (ids) => void MenuActionRunner.run(() => PlayerService.enqueue(ids)),
      edit: (id) => setDialog({ kind: "edit", id }),
      showInFolder: (id) => void MenuActionRunner.run(() => LibraryService.showInFolder(id)),
      properties: (id) => setDialog({ kind: "properties", id }),
      openArtist: (artist) => useUiStore.getState().openArtist(artist),
    }),
    [],
  );
  const closeDialog = () => setDialog(null);

  return (
    <>
      {menu && (
        <ContextMenu
          label={CONTEXT_MENU_LABELS.menu}
          items={TrackMenuItems.build(
            menu.ids,
            handlers,
            menu.ids.length === 1 ? menu.anchorArtist : null,
          )}
          origin={menu.origin}
          onClose={onClose}
        />
      )}
      {dialog?.kind === "edit" && <TagEditorDialog trackId={dialog.id} onClose={closeDialog} />}
      {dialog?.kind === "properties" && (
        <TrackPropertiesDialog trackId={dialog.id} onClose={closeDialog} />
      )}
    </>
  );
}
