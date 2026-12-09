import { type KeyboardEvent, useRef } from "react";

import { IconButton } from "../components/IconButton";
import { QUEUE_DRAWER_ID } from "../constants/layout";
import { QUEUE_LABELS } from "../constants/labels";
import { useDrawerFocus } from "../hooks/useDrawerFocus";
import { usePlayerStore } from "../state/usePlayerStore";
import { useUiStore } from "../state/useUiStore";
import { QueueSection } from "./QueueSection";
import { QueueTrackRow } from "./QueueTrackRow";
import { ThenList } from "./ThenList";
import { UpNextList } from "./UpNextList";

export function QueueDrawer() {
  const queueOpen = useUiStore((state) => state.queueOpen);
  if (!queueOpen) return null;
  return <OpenQueueDrawer />;
}

/** Mounted only while open, so focus handling follows opening and closing. */
function OpenQueueDrawer() {
  const drawer = useRef<HTMLElement>(null);
  const closeQueue = useUiStore((state) => state.closeQueue);
  const queue = usePlayerStore((state) => state.queue);
  const contextLabel = usePlayerStore((state) => state.player.context_label);
  const shuffle = usePlayerStore((state) => state.player.shuffle);
  const clearUpNext = usePlayerStore((state) => state.clearUpNext);
  useDrawerFocus(drawer);

  const closeOnEscape = (event: KeyboardEvent) => {
    if (event.key === "Escape") closeQueue();
  };
  const thenHeading = [
    contextLabel ? `${QUEUE_LABELS.thenFrom} ${contextLabel}` : QUEUE_LABELS.then,
    shuffle ? QUEUE_LABELS.shuffled : "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <aside
      ref={drawer}
      id={QUEUE_DRAWER_ID}
      className="queue"
      aria-label={QUEUE_LABELS.drawer}
      onKeyDown={closeOnEscape}
    >
      <div className="queue-head">
        <h2>{QUEUE_LABELS.title}</h2>
        <IconButton icon="close" label={QUEUE_LABELS.close} onClick={closeQueue} />
      </div>
      {queue && (
        <div className="queue-body">
          <QueueSection heading={QUEUE_LABELS.nowPlaying}>
            {queue.current === null ? (
              <p className="t-secondary">{QUEUE_LABELS.nothingPlaying}</p>
            ) : (
              <div className="queue-row queue-row--current">
                <QueueTrackRow id={queue.current} />
              </div>
            )}
          </QueueSection>
          {queue.up_next.length > 0 && (
            <QueueSection
              heading={QUEUE_LABELS.nextUp}
              action={
                <button type="button" className="queue-clear" onClick={() => void clearUpNext()}>
                  {QUEUE_LABELS.clear}
                </button>
              }
            >
              <UpNextList ids={queue.up_next} />
            </QueueSection>
          )}
          {queue.then_total > 0 && (
            <QueueSection heading={thenHeading}>
              <ThenList queue={queue} />
            </QueueSection>
          )}
        </div>
      )}
    </aside>
  );
}
