import { useCallback, useEffect, useMemo, useRef } from "react";

import { TRACK_LIST_LABELS } from "../constants/labels";
import { VIRTUALIZE_ABOVE } from "../constants/views";
import { useRevealRow } from "../hooks/useRevealRow";
import { useScrollMemory } from "../hooks/useScrollMemory";
import { usePlaylistReorder } from "../hooks/usePlaylistReorder";
import { useRowNavigation } from "../hooks/useRowNavigation";
import { useTrackMenu } from "../hooks/useTrackMenu";
import { usePlayerStore } from "../state/usePlayerStore";
import { useSelectionStore } from "../state/useSelectionStore";
import { useUiStore } from "../state/useUiStore";
import { EntryKeys } from "../utils/EntryKeys";
import type { RenderRow, RowActions, TrackListProps } from "../types/trackList";
import { TrackListHead } from "./TrackListHead";
import { TrackMenuHost } from "./TrackMenuHost";
import { TrackRow } from "./TrackRow";
import { VirtualRows } from "./VirtualRows";

/** The scrolling list of rows; above `VIRTUALIZE_ABOVE` tracks only the visible window is drawn. */
export function TrackList({ tracks, playlistId, onPlay, onOpenArtist }: TrackListProps) {
  const scrollRef = useRef<HTMLDivElement>(null);
  const rowsRef = useRef<HTMLDivElement>(null);
  // Only these two fields: the position event arrives about 4 times a second and must not redraw the list.
  const currentId = usePlayerStore((state) => state.player.current);
  const playing = usePlayerStore((state) => state.player.playing);
  const selection = useSelectionStore((state) => state.selection);
  const view = useUiStore((state) => state.view);
  const searching = useUiStore((state) => state.query.trim() !== "");
  useScrollMemory(scrollRef, view);

  const order = useMemo(() => tracks.map((track) => track.id), [tracks]);
  const virtual = tracks.length > VIRTUALIZE_ABOVE;
  const revealIndex = useRevealRow(scrollRef, rowsRef, order, virtual);
  const keys = useMemo(() => EntryKeys.forIds(order), [order]);
  const navigation = useRowNavigation(keys);
  // A search shows only some of the playlist's entries, so a row's place is no longer its index there.
  const reorderable = playlistId !== undefined && !searching;
  const binding = usePlaylistReorder({
    playlistId: playlistId ?? 0,
    order,
    listRef: rowsRef,
    activate: navigation.activate,
  });
  // Null outside a playlist, so a plain list's rows keep their identity between renders.
  const reorder = reorderable ? binding : null;
  const { menu, openMenu, closeMenu } = useTrackMenu(order);

  // A selection never outlives its rows or its view.
  useEffect(() => useSelectionStore.getState().keepOnly(order), [order]);
  useEffect(() => () => useSelectionStore.getState().clear(), []);

  const select = useCallback<RowActions["onSelect"]>(
    (track, modifiers) => useSelectionStore.getState().apply(order, track.id, modifiers),
    [order],
  );

  const renderRow: RenderRow = useCallback(
    (track, index) => (
      <TrackRow
        key={keys[index]}
        track={track}
        index={index}
        setSize={tracks.length}
        current={track.id === currentId}
        playing={playing && track.id === currentId}
        selected={selection.has(track.id)}
        tabbable={keys[index] === navigation.tabbableKey}
        menuOpen={menu?.anchorId === track.id}
        reorder={
          reorder
            ? { rowProps: reorder.rowProps(index), handleProps: reorder.handleProps(index) }
            : undefined
        }
        focusRef={keys[index] === navigation.tabbableKey ? navigation.focusRef : undefined}
        onPlay={onPlay}
        onOpenArtist={onOpenArtist}
        onSelect={select}
        onOpenMenu={openMenu}
        onFocusRow={navigation.onFocusRow}
      />
    ),
    [
      keys,
      tracks.length,
      reorder,
      currentId,
      playing,
      selection,
      menu?.anchorId,
      navigation.tabbableKey,
      navigation.focusRef,
      navigation.onFocusRow,
      select,
      onPlay,
      onOpenArtist,
      openMenu,
    ],
  );

  return (
    <div className={reorder ? "list-wrap list-wrap--reorderable" : "list-wrap"} ref={scrollRef}>
      <TrackListHead />
      <div
        ref={rowsRef}
        className="rows"
        role="listbox"
        aria-multiselectable="true"
        aria-label={TRACK_LIST_LABELS.list}
        onKeyDown={navigation.onKeyDown}
      >
        {virtual ? (
          <VirtualRows
            tracks={tracks}
            rowKeys={keys}
            activeIndex={navigation.activeIndex}
            scrollTarget={navigation.scrollTarget}
            revealIndex={revealIndex}
            scrollRef={scrollRef}
            renderRow={renderRow}
          />
        ) : (
          tracks.map(renderRow)
        )}
      </div>
      {reorder && (
        <p className="visually-hidden" role="status" aria-live="polite">
          {reorder.announcement}
        </p>
      )}
      <TrackMenuHost menu={menu} onClose={closeMenu} />
    </div>
  );
}
