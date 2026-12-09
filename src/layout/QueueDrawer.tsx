import { useOverlayMode } from "../hooks/useOverlayMode";
import { useUiStore } from "../state/useUiStore";
import { OverlayQueueDrawer } from "./OverlayQueueDrawer";
import { QueueDrawerFrame } from "./QueueDrawerFrame";

/** The play queue: docked beside the list when wide, a modal overlay when narrow. */
export function QueueDrawer() {
  const queueOpen = useUiStore((state) => state.queueOpen);
  const overlay = useOverlayMode();
  if (!queueOpen) {
    return null;
  }
  return overlay ? <OverlayQueueDrawer /> : <QueueDrawerFrame />;
}
