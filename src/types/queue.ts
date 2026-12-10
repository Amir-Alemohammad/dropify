import type { KeyboardEvent, PointerEvent, ReactNode, RefObject } from "react";

import type { QueueSnapshot } from "./generated/QueueSnapshot";
import type { TrackId } from "./generated/TrackId";

export interface RowReorderOptions {
  /** The element that holds the rows, when the caller also needs it; the hook makes its own otherwise. */
  listRef?: RefObject<HTMLElement | null>;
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

export interface QueueSectionProps {
  heading: string;
  /** A control at the end of the heading line, such as Clear. */
  action?: ReactNode | false;
  children: ReactNode;
}

export interface QueueTrackRowProps {
  id: TrackId;
  /** Makes the row a button that plays this entry; without it the row only shows. */
  onPlay?: () => void;
  /** Extra controls after the track, such as the remove button. */
  trailing?: ReactNode;
}

export interface ThenListProps {
  queue: QueueSnapshot;
}

export interface UpNextListProps {
  ids: TrackId[];
}

export interface QueueDrawerFrameProps {
  /** Set by the overlay, which needs the element to trap focus in. */
  frameRef?: RefObject<HTMLElement>;
  /** The overlay is a modal dialog; the docked drawer is a plain complementary region. */
  modal?: boolean;
}
