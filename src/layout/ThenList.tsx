import { QUEUE_LABELS } from "../constants/labels";
import { QUEUE_THEN_LIMIT } from "../constants/queue";
import { usePlayerStore } from "../state/usePlayerStore";
import type { QueueSnapshot } from "../types/generated/QueueSnapshot";
import { QueueTrackRow } from "./QueueTrackRow";

/** The first part of the rest of the context, then how many more there are. Click plays an entry. */
export function ThenList({ queue }: { queue: QueueSnapshot }) {
  const jumpTo = usePlayerStore((state) => state.jumpTo);
  const shown = queue.then.slice(0, QUEUE_THEN_LIMIT);
  const hidden = queue.then_total - shown.length;

  return (
    <>
      <ul className="queue-list">
        {shown.map((id, position) => (
          <li key={`${position}-${id}`} className="queue-row">
            {/* The core counts up next first, then the rest of the context. */}
            <QueueTrackRow id={id} onPlay={() => void jumpTo(queue.up_next.length + position)} />
          </li>
        ))}
      </ul>
      {hidden > 0 && <p className="queue-more t-secondary">{QUEUE_LABELS.andMore(hidden)}</p>}
    </>
  );
}
