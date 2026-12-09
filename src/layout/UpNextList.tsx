import { type RefObject, useEffect, useRef, useState } from "react";

import { IconButton } from "../components/IconButton";
import { QUEUE_LABELS } from "../constants/labels";
import { useRowReorder } from "../hooks/useRowReorder";
import { usePlayerStore } from "../state/usePlayerStore";
import type { TrackId } from "../types/generated/TrackId";
import { EntryKeys } from "../utils/EntryKeys";
import { QueueTrackRow } from "./QueueTrackRow";

/** The tracks the owner added: click to play, × to remove, drag the grip or Alt+Up/Down to reorder. */
export function UpNextList({ ids }: { ids: TrackId[] }) {
  const jumpTo = usePlayerStore((state) => state.jumpTo);
  const removeUpNext = usePlayerStore((state) => state.removeUpNext);
  const moveUpNext = usePlayerStore((state) => state.moveUpNext);
  const [moving, setMoving] = useState(false);
  const keys = EntryKeys.forIds(ids);
  /** Where keyboard focus goes once the queue answers a move it started; null when focus is elsewhere. */
  const focusIndex = useRef<number | null>(null);

  const { listRef, rowProps, handleProps, announcement } = useRowReorder({
    count: ids.length,
    busy: moving,
    onMove: (from, to) => void applyMove(from, to),
    describeMove: (from, to) => QUEUE_LABELS.moved(from, to, ids.length),
  });

  async function applyMove(from: number, to: number): Promise<void> {
    const row = listRef.current?.querySelector(`[data-row-index="${from}"]`);
    focusIndex.current = row?.contains(document.activeElement) ? to : null;
    const before = usePlayerStore.getState().queue;
    setMoving(true);
    try {
      await moveUpNext(from, to);
    } finally {
      // A failed move leaves the snapshot as it was; nothing will arrive to move focus for.
      if (usePlayerStore.getState().queue === before) {
        focusIndex.current = null;
      }
      setMoving(false);
    }
  }

  useEffect(() => {
    if (focusIndex.current === null) {
      return;
    }
    const row = listRef.current?.querySelector(`[data-row-index="${focusIndex.current}"]`);
    row?.querySelector<HTMLElement>("button")?.focus();
    focusIndex.current = null;
  }, [ids, listRef]);

  return (
    <>
      <ul className="queue-list" ref={listRef as RefObject<HTMLUListElement>}>
        {ids.map((id, index) => (
          <li
            key={keys[index]}
            data-row-key={keys[index]}
            className="queue-row"
            {...rowProps(index)}
          >
            <span className="queue-row__grip" aria-hidden="true" {...handleProps(index)}>
              ⠿
            </span>
            <QueueTrackRow
              id={id}
              onPlay={() => void jumpTo(index)}
              trailing={
                <IconButton
                  icon="close"
                  label={QUEUE_LABELS.remove}
                  onClick={() => void removeUpNext(index)}
                />
              }
            />
          </li>
        ))}
      </ul>
      <p className="visually-hidden" role="status" aria-live="polite">
        {announcement}
      </p>
    </>
  );
}
