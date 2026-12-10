import { useEffect, useRef, useState } from "react";

import { ROW_SELECTOR } from "../constants/reorder";
import type {
  RowDrag,
  RowHandleProps,
  RowProps,
  RowReorderBinding,
  RowReorderOptions,
} from "../types/queue";
import { EdgeScroller } from "../utils/EdgeScroller";

/**
 * Reordering for any vertical list of rows: drag a row's grip with the pointer, or press
 * Alt+Up / Alt+Down on a focused row. It knows nothing about what the rows hold; the caller
 * turns a move into its own command. Escape, a cancelled pointer or a lost capture abort a drag.
 */
export function useRowReorder({
  listRef: givenListRef,
  count,
  onMove,
  describeMove,
  busy = false,
}: RowReorderOptions): RowReorderBinding {
  const ownListRef = useRef<HTMLElement | null>(null);
  const listRef = givenListRef ?? ownListRef;
  const [drag, setDragState] = useState<RowDrag | null>(null);
  /** The same drag as `drag`, but current between renders, so a quick move then release commits the right row. */
  const liveDrag = useRef<RowDrag | null>(null);
  const [announcement, setAnnouncement] = useState("");

  function setDrag(next: RowDrag | null): void {
    liveDrag.current = next;
    setDragState(next);
  }

  const dragging = drag !== null;

  useEffect(() => {
    if (!dragging) {
      return;
    }
    function abortOnEscape(event: KeyboardEvent) {
      if (event.key === "Escape") {
        // Only the drag ends; whatever else listens for Escape (an overlay) never sees it.
        event.stopPropagation();
        setDrag(null);
      }
    }
    document.addEventListener("keydown", abortOnEscape, true);
    return () => document.removeEventListener("keydown", abortOnEscape, true);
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
    const current = liveDrag.current;
    if (current) {
      move(current.from, current.over);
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
        const current = liveDrag.current;
        if (current) {
          EdgeScroller.nudge(listRef.current, event.clientY);
          setDrag({ from: current.from, over: rowAt(event.clientY) });
        }
      },
      onPointerUp: finishDrag,
      onPointerCancel: () => setDrag(null),
      onLostPointerCapture: () => setDrag(null),
    };
  }

  return { listRef, rowProps, handleProps, announcement };
}
