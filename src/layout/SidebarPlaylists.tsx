import { type RefObject, useState } from "react";

import { BidiText } from "../components/BidiText";
import { IconButton } from "../components/IconButton";
import { NewPlaylistInput } from "../components/NewPlaylistInput";
import { PLAYLIST_LABELS } from "../constants/labels";
import { PLAYLISTS_HEADING } from "../constants/layout";
import { useRowReorder } from "../hooks/useRowReorder";
import { MenuActionRunner } from "../services/library/MenuActionRunner";
import { PlaylistService } from "../services/PlaylistService";
import { usePlaylistStore } from "../state/usePlaylistStore";
import { useUiStore } from "../state/useUiStore";

/** The PLAYLISTS section of the sidebar: open one, make a new one, drag a grip or press Alt+Up/Down to reorder. */
export function SidebarPlaylists() {
  const playlists = usePlaylistStore((state) => state.playlists);
  const view = useUiStore((state) => state.view);
  const playlistId = useUiStore((state) => state.playlistId);
  const openPlaylist = useUiStore((state) => state.openPlaylist);
  const [naming, setNaming] = useState(false);
  const [moving, setMoving] = useState(false);

  async function applyMove(from: number, to: number): Promise<void> {
    setMoving(true);
    try {
      await MenuActionRunner.run(() => PlaylistService.movePlaylist(from, to));
    } finally {
      setMoving(false);
    }
  }

  const { listRef, rowProps, handleProps, announcement } = useRowReorder({
    count: playlists.length,
    busy: moving,
    onMove: (from, to) => void applyMove(from, to),
    describeMove: (from, to) => PLAYLIST_LABELS.moved(from, to, playlists.length),
  });

  return (
    <section aria-label={PLAYLIST_LABELS.list}>
      <div className="pl-heading">
        <p className="t-label pl-section">{PLAYLISTS_HEADING}</p>
        <IconButton
          icon="plus"
          label={PLAYLIST_LABELS.newPlaylist}
          onClick={() => setNaming(true)}
        />
      </div>
      {naming && (
        <NewPlaylistInput onCreated={() => setNaming(false)} onCancel={() => setNaming(false)} />
      )}
      {playlists.length === 0 && !naming && <p className="pl-empty">{PLAYLIST_LABELS.none}</p>}
      <ul className="nav pl-list" ref={listRef as RefObject<HTMLUListElement>}>
        {playlists.map((playlist, index) => (
          <li key={playlist.id} className="pl-row" {...rowProps(index)}>
            <span
              className="pl-row__grip"
              aria-hidden="true"
              title={PLAYLIST_LABELS.grip}
              {...handleProps(index)}
            >
              ⠿
            </span>
            <button
              type="button"
              aria-current={view === "playlist" && playlistId === playlist.id ? "page" : undefined}
              onClick={() => openPlaylist(playlist.id)}
            >
              <BidiText text={playlist.name} />
            </button>
          </li>
        ))}
      </ul>
      <p className="visually-hidden" role="status" aria-live="polite">
        {announcement}
      </p>
    </section>
  );
}
