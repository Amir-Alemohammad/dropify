import { Icon } from "../components/Icon";
import { useUiStore } from "../state/useUiStore";

/** Empty drawer frame; the queue content arrives with spec 008. */
export function QueueDrawer() {
  const queueOpen = useUiStore((state) => state.queueOpen);
  const closeQueue = useUiStore((state) => state.closeQueue);

  if (!queueOpen) return null;
  return (
    <aside className="queue" aria-label="Play queue">
      <div className="queue-head">
        <h2>Queue</h2>
        <button type="button" className="icon-btn" aria-label="Close queue" onClick={closeQueue}>
          <Icon name="close" />
        </button>
      </div>
    </aside>
  );
}
