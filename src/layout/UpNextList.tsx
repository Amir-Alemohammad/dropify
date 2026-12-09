import { IconButton } from "../components/IconButton";
import { QUEUE_LABELS } from "../constants/labels";
import { useRowReorder } from "../hooks/useRowReorder";
import { usePlayerStore } from "../state/usePlayerStore";
import type { TrackId } from "../types/generated/TrackId";
import { QueueTrackRow } from "./QueueTrackRow";

/** The tracks the owner added: click to play, × to remove, drag or Alt+Up/Down to reorder. */
export function UpNextList({ ids }: { ids: TrackId[] }) {
  const jumpTo = usePlayerStore((state) => state.jumpTo);
  const removeUpNext = usePlayerStore((state) => state.removeUpNext);
  const moveUpNext = usePlayerStore((state) => state.moveUpNext);
  const { rowProps, announcement } = useRowReorder({
    count: ids.length,
    onMove: (from, to) => void moveUpNext(from, to),
    describeMove: (from, to) => QUEUE_LABELS.moved(from, to, ids.length),
  });

  return (
    <>
      <ul className="queue-list">
        {ids.map((id, index) => (
          // The same track can be queued twice, so the position is part of the key.
          <li key={`${index}-${id}`} className="queue-row" {...rowProps(index)}>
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
