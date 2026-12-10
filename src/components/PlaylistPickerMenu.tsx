import { useState } from "react";

import { PLAYLIST_LABELS } from "../constants/labels";
import { PlaylistMenuActions } from "../services/library/PlaylistMenuActions";
import { usePlaylistStore } from "../state/usePlaylistStore";
import type { MenuItem } from "../types/menu";
import type { PickerStage, PlaylistPickerMenuProps } from "../types/playlist";
import type { Playlist } from "../types/generated/Playlist";
import { ConfirmInline } from "./ConfirmInline";
import { ContextMenu } from "./ContextMenu";
import { NewPlaylistInput } from "./NewPlaylistInput";

/**
 * The Add to playlist picker, opened where the track menu was: the playlists and New playlist…,
 * then, when asked, the duplicate question or the name field. Each step is its own menu, so
 * focus, arrow keys, Escape and the viewport clamp are the ones of every other menu.
 */
export function PlaylistPickerMenu({ ids, origin, onClose }: PlaylistPickerMenuProps) {
  const playlists = usePlaylistStore((state) => state.playlists);
  const [stage, setStage] = useState<PickerStage>({ kind: "pick" });

  async function addAndClose(playlist: Playlist, allowDuplicates: boolean): Promise<void> {
    await PlaylistMenuActions.add(playlist, ids, allowDuplicates);
    onClose();
  }

  function choose(playlist: Playlist): void {
    if (PlaylistMenuActions.needsConfirmation(playlist, ids)) {
      setStage({ kind: "confirm", playlist });
    } else {
      void addAndClose(playlist, false);
    }
  }

  const items: MenuItem[] = [
    ...playlists.map((playlist) => ({
      id: `playlist-${playlist.id}`,
      label: playlist.name,
      keepOpen: true,
      onSelect: () => choose(playlist),
    })),
    {
      id: "new-playlist",
      label: PLAYLIST_LABELS.newPlaylistItem,
      separatorBefore: playlists.length > 0,
      keepOpen: true,
      onSelect: () => setStage({ kind: "name" }),
    },
  ];

  // The key remounts the menu at each step, so focus lands on the new content.
  switch (stage.kind) {
    case "confirm":
      return (
        <ContextMenu
          key="confirm"
          label={PLAYLIST_LABELS.pickerMenu}
          origin={origin}
          onClose={onClose}
        >
          <ConfirmInline
            message={PLAYLIST_LABELS.alreadyIn(stage.playlist.name)}
            confirmLabel={PLAYLIST_LABELS.yes}
            cancelLabel={PLAYLIST_LABELS.no}
            onConfirm={() => void addAndClose(stage.playlist, true)}
            onCancel={onClose}
          />
        </ContextMenu>
      );
    case "name":
      return (
        <ContextMenu
          key="name"
          label={PLAYLIST_LABELS.pickerMenu}
          origin={origin}
          onClose={onClose}
        >
          <NewPlaylistInput
            onCreated={(playlist) => addAndClose(playlist, false)}
            onCancel={onClose}
          />
        </ContextMenu>
      );
    case "pick":
      return (
        <ContextMenu
          key="pick"
          label={PLAYLIST_LABELS.pickerMenu}
          items={items}
          origin={origin}
          onClose={onClose}
        />
      );
  }
}
