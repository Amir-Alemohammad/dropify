import type { DragEvent, KeyboardEvent } from "react";

export interface RowReorderOptions {
  /** How many rows the list has. */
  count: number;
  /** Called once per finished gesture, with the row moved from and the position it should take. */
  onMove: (from: number, to: number) => void;
  /** The message announced to screen readers after a move. */
  describeMove: (from: number, to: number) => string;
}

/** What a list row spreads on itself to take part in reordering. */
export interface RowReorderProps {
  draggable: true;
  "data-dragging": boolean;
  "data-drop-target": boolean;
  onDragStart: (event: DragEvent<HTMLElement>) => void;
  onDragOver: (event: DragEvent<HTMLElement>) => void;
  onDrop: (event: DragEvent<HTMLElement>) => void;
  onDragEnd: () => void;
  onKeyDown: (event: KeyboardEvent<HTMLElement>) => void;
}

export interface RowReorderBinding {
  rowProps: (index: number) => RowReorderProps;
  /** Text for an `aria-live` region; changes after every keyboard or drop move. */
  announcement: string;
}
