import { useCallback, useEffect, useMemo, useRef } from "react";

import { TRACK_LIST_LABELS } from "../constants/labels";
import { VIRTUALIZE_ABOVE } from "../constants/views";
import { useRevealRow } from "../hooks/useRevealRow";
import { useScrollMemory } from "../hooks/useScrollMemory";
import { useRowNavigation } from "../hooks/useRowNavigation";
import { useTrackMenu } from "../hooks/useTrackMenu";
import { usePlayerStore } from "../state/usePlayerStore";
import { useSelectionStore } from "../state/useSelectionStore";
import { useUiStore } from "../state/useUiStore";
import type { RenderRow, RowActions, TrackListProps } from "../types/trackList";
import { TrackListHead } from "./TrackListHead";
import { TrackMenuHost } from "./TrackMenuHost";
import { TrackRow } from "./TrackRow";
import { VirtualRows } from "./VirtualRows";

/** The scrolling list of rows; above `VIRTUALIZE_ABOVE` tracks only the visible window is drawn. */
export function TrackList({ tracks, onPlay, onOpenArtist }: TrackListProps) {
  const scrollRef = useRef<HTMLDivElement>(null);
  const rowsRef = useRef<HTMLDivElement>(null);
  // Only these two fields: the position event arrives about 4 times a second and must not redraw the list.
  const currentId = usePlayerStore((state) => state.player.current);
  const playing = usePlayerStore((state) => state.player.playing);
  const selection = useSelectionStore((state) => state.selection);
  const view = useUiStore((state) => state.view);
  useScrollMemory(scrollRef, view);

  const order = useMemo(() => tracks.map((track) => track.id), [tracks]);
  const virtual = tracks.length > VIRTUALIZE_ABOVE;
  const revealIndex = useRevealRow(scrollRef, rowsRef, order, virtual);
  const navigation = useRowNavigation(order);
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
        key={track.id}
        track={track}
        index={index}
        setSize={tracks.length}
        current={track.id === currentId}
        playing={playing && track.id === currentId}
        selected={selection.has(track.id)}
        tabbable={track.id === navigation.tabbableId}
        menuOpen={menu?.anchorId === track.id}
        focusRef={track.id === navigation.tabbableId ? navigation.focusRef : undefined}
        onPlay={onPlay}
        onOpenArtist={onOpenArtist}
        onSelect={select}
        onOpenMenu={openMenu}
        onFocusRow={navigation.onFocusRow}
      />
    ),
    [
      tracks.length,
      currentId,
      playing,
      selection,
      menu?.anchorId,
      navigation.tabbableId,
      navigation.focusRef,
      navigation.onFocusRow,
      select,
      onPlay,
      onOpenArtist,
      openMenu,
    ],
  );

  return (
    <div className="list-wrap" ref={scrollRef}>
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
      <TrackMenuHost menu={menu} onClose={closeMenu} />
    </div>
  );
}
