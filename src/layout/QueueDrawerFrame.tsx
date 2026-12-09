import type { KeyboardEvent } from "react";

import { IconButton } from "../components/IconButton";
import { PLAYER_LABELS, QUEUE_LABELS } from "../constants/labels";
import { QUEUE_DRAWER_ID } from "../constants/layout";
import { EMPTY_QUEUE_SNAPSHOT } from "../constants/player";
import { usePlayerStore } from "../state/usePlayerStore";
import { useUiStore } from "../state/useUiStore";
import type { QueueDrawerFrameProps } from "../types/queue";
import { QueueText } from "../utils/QueueText";
import { QueueSection } from "./QueueSection";
import { QueueTrackRow } from "./QueueTrackRow";
import { ThenList } from "./ThenList";
import { UpNextList } from "./UpNextList";

/** The queue panel: now playing, up next and the rest of the context. */
export function QueueDrawerFrame({ frameRef, modal = false }: QueueDrawerFrameProps) {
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
      role={modal ? "dialog" : undefined}
      aria-modal={modal ? true : undefined}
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
