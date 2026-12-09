import type { KeyboardEvent, PointerEvent, RefObject } from "react";

export interface RowReorderOptions {
  /** How many rows the list has. */
  count: number;
  /** Called once per finished gesture, with the row moved from and the position it should take. */
  onMove: (from: number, to: number) => void;
  /** The message announced to screen readers after a move. */
  describeMove: (from: number, to: number) => string;
  /** While true, new gestures are ignored (for example while the last move is still being applied). */
  busy?: boolean;
}

/** An unfinished drag: the row being moved and the row it is currently over. */
export interface RowDrag {
  from: number;
  over: number;
}

/** Spread on the grip a row is dragged by. */
export interface RowHandleProps {
  onPointerDown: (event: PointerEvent<HTMLElement>) => void;
  onPointerMove: (event: PointerEvent<HTMLElement>) => void;
  onPointerUp: () => void;
  onPointerCancel: () => void;
  onLostPointerCapture: () => void;
}

/** Spread on the row itself. */
export interface RowProps {
  "data-row-index": number;
  "data-dragging": boolean;
  /** Where the dragged row would land relative to this row, or undefined when it is not the target. */
  "data-drop-edge": "before" | "after" | undefined;
  onKeyDown: (event: KeyboardEvent<HTMLElement>) => void;
}

export interface RowReorderBinding {
  /** Ref for the element that holds all the rows; their geometry decides where a drag lands. */
  listRef: RefObject<HTMLElement | null>;
  rowProps: (index: number) => RowProps;
  handleProps: (index: number) => RowHandleProps;
  /** Text for an `aria-live` region; changes after every keyboard or drag move. */
  announcement: string;
}
