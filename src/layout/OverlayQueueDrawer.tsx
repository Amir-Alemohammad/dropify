import { useRef } from "react";

import { useOverlayDrawer } from "../hooks/useOverlayDrawer";
import { useUiStore } from "../state/useUiStore";
import { QueueDrawerFrame } from "./QueueDrawerFrame";

/** Mounted only while open at a narrow width, so the overlay behaviour follows opening and closing. */
export function OverlayQueueDrawer() {
  const drawer = useRef<HTMLElement>(null);
  const closeQueue = useUiStore((state) => state.closeQueue);
  useOverlayDrawer(drawer, closeQueue);
  return <QueueDrawerFrame frameRef={drawer} modal />;
}
