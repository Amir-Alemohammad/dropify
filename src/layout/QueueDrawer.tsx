import { IconButton } from "../components/IconButton";
import { QUEUE_DRAWER_ID } from "../constants/layout";
import { useUiStore } from "../state/useUiStore";

/** Empty drawer frame; the queue content arrives with spec 008. */
export function QueueDrawer() {
  const queueOpen = useUiStore((state) => state.queueOpen);
  const closeQueue = useUiStore((state) => state.closeQueue);

  if (!queueOpen) return null;
  return (
    <aside id={QUEUE_DRAWER_ID} className="queue" aria-label="Play queue">
      <div className="queue-head">
        <h2>Queue</h2>
        <IconButton icon="close" label="Close queue" onClick={closeQueue} />
      </div>
    </aside>
  );
}
