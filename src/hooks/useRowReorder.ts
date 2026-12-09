import { useEffect, useRef, useState } from "react";

import type {
  RowDrag,
  RowHandleProps,
  RowProps,
  RowReorderBinding,
  RowReorderOptions,
} from "../types/queue";

const ROW_SELECTOR = "[data-row-index]";

/**
 * Reordering for any vertical list of rows: drag a row's grip with the pointer, or press
 * Alt+Up / Alt+Down on a focused row. It knows nothing about what the rows hold; the caller
 * turns a move into its own command. Escape, a cancelled pointer or a lost capture abort a drag.
 */
export function useRowReorder({
  count,
  onMove,
  describeMove,
  busy = false,
}: RowReorderOptions): RowReorderBinding {
  const listRef = useRef<HTMLElement | null>(null);
  const [drag, setDrag] = useState<RowDrag | null>(null);
  const [announcement, setAnnouncement] = useState("");

  const dragging = drag !== null;

  useEffect(() => {
    if (!dragging) {
      return;
    }
    function abortOnEscape(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setDrag(null);
      }
    }
    document.addEventListener("keydown", abortOnEscape);
    return () => document.removeEventListener("keydown", abortOnEscape);
  }, [dragging]);

  function move(from: number, to: number): void {
    if (busy || from === to || to < 0 || to >= count) {
      return;
    }
    onMove(from, to);
    setAnnouncement(describeMove(from, to));
  }

  /** The row under the pointer's height; above or below the list it is the first or last row. */
  function rowAt(clientY: number): number {
    const rows = Array.from(listRef.current?.querySelectorAll<HTMLElement>(ROW_SELECTOR) ?? []);
    const hovered = rows.find((row) => clientY < row.getBoundingClientRect().bottom);
    return Number((hovered ?? rows[rows.length - 1])?.dataset.rowIndex ?? 0);
  }

  function finishDrag(): void {
    if (drag) {
      move(drag.from, drag.over);
    }
    setDrag(null);
  }

  function dropEdge(index: number): "before" | "after" | undefined {
    if (!drag || drag.over !== index || drag.from === index) {
      return undefined;
    }
    return drag.from > index ? "before" : "after";
  }

  function rowProps(index: number): RowProps {
    return {
      "data-row-index": index,
      "data-dragging": drag?.from === index,
      "data-drop-edge": dropEdge(index),
      onKeyDown: (event) => {
        if (!event.altKey || (event.key !== "ArrowUp" && event.key !== "ArrowDown")) {
          return;
        }
        event.preventDefault();
        move(index, index + (event.key === "ArrowUp" ? -1 : 1));
      },
    };
  }

  function handleProps(index: number): RowHandleProps {
    return {
      onPointerDown: (event) => {
        if (busy || event.button !== 0) {
          return;
        }
        event.currentTarget.setPointerCapture?.(event.pointerId);
        setDrag({ from: index, over: index });
      },
      onPointerMove: (event) => {
        if (drag) {
          setDrag({ from: drag.from, over: rowAt(event.clientY) });
        }
      },
      onPointerUp: finishDrag,
      onPointerCancel: () => setDrag(null),
      onLostPointerCapture: () => setDrag(null),
    };
  }

  return { listRef, rowProps, handleProps, announcement };
}
