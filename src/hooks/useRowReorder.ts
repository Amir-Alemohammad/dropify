import { useState } from "react";

import type { RowReorderBinding, RowReorderOptions, RowReorderProps } from "../types/queue";

/**
 * Reordering for any list of rows: drag a row onto another, or press Alt+Up / Alt+Down on a focused
 * row. It knows nothing about what the rows hold; the caller turns a move into its own command.
 */
export function useRowReorder({
  count,
  onMove,
  describeMove,
}: RowReorderOptions): RowReorderBinding {
  const [dragFrom, setDragFrom] = useState<number | null>(null);
  const [dropOn, setDropOn] = useState<number | null>(null);
  const [announcement, setAnnouncement] = useState("");

  function move(from: number, to: number): void {
    if (from === to || to < 0 || to >= count) {
      return;
    }
    onMove(from, to);
    setAnnouncement(describeMove(from, to));
  }

  function endDrag(): void {
    setDragFrom(null);
    setDropOn(null);
  }

  function rowProps(index: number): RowReorderProps {
    return {
      draggable: true,
      "data-dragging": dragFrom === index,
      "data-drop-target": dragFrom !== null && dropOn === index && dragFrom !== index,
      onDragStart: (event) => {
        event.dataTransfer.effectAllowed = "move";
        setDragFrom(index);
      },
      onDragOver: (event) => {
        if (dragFrom === null) {
          return;
        }
        event.preventDefault();
        setDropOn(index);
      },
      onDrop: (event) => {
        event.preventDefault();
        if (dragFrom !== null) {
          move(dragFrom, index);
        }
        endDrag();
      },
      onDragEnd: endDrag,
      onKeyDown: (event) => {
        if (!event.altKey || (event.key !== "ArrowUp" && event.key !== "ArrowDown")) {
          return;
        }
        event.preventDefault();
        move(index, index + (event.key === "ArrowUp" ? -1 : 1));
      },
    };
  }

  return { rowProps, announcement };
}
