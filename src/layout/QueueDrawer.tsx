import { type KeyboardEvent, type RefObject, useRef } from "react";

import { IconButton } from "../components/IconButton";
import { PLAYER_LABELS, QUEUE_LABELS } from "../constants/labels";
import { QUEUE_DRAWER_ID } from "../constants/layout";
import { EMPTY_QUEUE_SNAPSHOT } from "../constants/player";
import { useOverlayDrawer } from "../hooks/useOverlayDrawer";
import { useOverlayMode } from "../hooks/useOverlayMode";
import { usePlayerStore } from "../state/usePlayerStore";
import { useUiStore } from "../state/useUiStore";
import { QueueText } from "../utils/QueueText";
import { QueueSection } from "./QueueSection";
import { QueueTrackRow } from "./QueueTrackRow";
import { ThenList } from "./ThenList";
import { UpNextList } from "./UpNextList";

export function QueueDrawer() {
  const queueOpen = useUiStore((state) => state.queueOpen);
  const overlay = useOverlayMode();
  if (!queueOpen) {
    return null;
  }
  return overlay ? <OverlayQueueDrawer /> : <QueueDrawerFrame />;
}

/** Mounted only while open at a narrow width, so the overlay behaviour follows opening and closing. */
function OverlayQueueDrawer() {
  const drawer = useRef<HTMLElement>(null);
  const closeQueue = useUiStore((state) => state.closeQueue);
  useOverlayDrawer(drawer, closeQueue);
  return <QueueDrawerFrame frameRef={drawer} />;
}

function QueueDrawerFrame({ frameRef }: { frameRef?: RefObject<HTMLElement> }) {
  const closeQueue = useUiStore((state) => state.closeQueue);
  const queue = usePlayerStore((state) => state.queue) ?? EMPTY_QUEUE_SNAPSHOT;
  const contextLabel = usePlayerStore((state) => state.player.context_label);
  const shuffle = usePlayerStore((state) => state.player.shuffle);
  const clearUpNext = usePlayerStore((state) => state.clearUpNext);

  const closeOnEscape = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      closeQueue();
    }
  };

  return (
    <aside
      ref={frameRef}
      id={QUEUE_DRAWER_ID}
      className="queue"
      aria-label={QUEUE_LABELS.drawer}
      onKeyDown={closeOnEscape}
    >
      <div className="queue-head">
        <h2>{QUEUE_LABELS.title}</h2>
        <IconButton icon="close" label={QUEUE_LABELS.close} onClick={closeQueue} />
      </div>
      <div className="queue-body">
        <QueueSection heading={QUEUE_LABELS.nowPlaying}>
          {queue.current === null ? (
            <p className="queue-empty t-secondary">{PLAYER_LABELS.emptyTitle}</p>
          ) : (
            <div className="queue-row queue-row--current">
              <QueueTrackRow id={queue.current} />
            </div>
          )}
        </QueueSection>
        <QueueSection
          heading={QUEUE_LABELS.nextUp}
          action={
            queue.up_next.length > 0 && (
              <button type="button" className="queue-clear" onClick={() => void clearUpNext()}>
                {QUEUE_LABELS.clear}
              </button>
            )
          }
        >
          {queue.up_next.length > 0 ? (
            <UpNextList ids={queue.up_next} />
          ) : (
            <p className="queue-empty t-secondary">{QUEUE_LABELS.nextUpEmpty}</p>
          )}
        </QueueSection>
        <QueueSection heading={QueueText.thenHeading(contextLabel, shuffle)}>
          {queue.then_total > 0 ? (
            <ThenList queue={queue} />
          ) : (
            <p className="queue-empty t-secondary">{QUEUE_LABELS.thenEmpty}</p>
          )}
        </QueueSection>
      </div>
    </aside>
  );
}
