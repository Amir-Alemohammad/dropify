import type { ContextKind } from "./generated/ContextKind";
import type { PlayContext } from "./generated/PlayContext";
import type { PlayerState } from "./generated/PlayerState";
import type { QueueSnapshot } from "./generated/QueueSnapshot";

/** The core events whose order command answers must respect. */
export type PlayerEventKind = "state" | "queue";

export interface PlayerData {
  player: PlayerState;
  /** Null until the first queue snapshot arrives. */
  queue: QueueSnapshot | null;
  /**
   * Where the playing context came from, as last started from this window; null when the
   * session was restored (the core reports only the context's label).
   */
  source: ContextKind | null;
  /** The volume last asked for while its answer is still on the way; steps start from it. */
  pendingVolume: number | null;
}

export interface PlayerActions {
  /** Loads the player state and queue, then follows the core's events; resolves to the unsubscribe function. */
  start: () => Promise<() => void>;
  playContext: (context: PlayContext, start: number) => Promise<void>;
  togglePlay: () => Promise<void>;
  togglePlayInContext: (context: PlayContext) => Promise<void>;
  seek: (positionMs: number) => Promise<void>;
  next: () => Promise<void>;
  previous: () => Promise<void>;
  setShuffle: (shuffle: boolean) => Promise<void>;
  cycleRepeat: () => Promise<void>;
  setVolume: (volume: number) => Promise<void>;
  /** The pending volume if there is one, else the core's. */
  requestedVolume: () => number;
  toggleMute: () => Promise<void>;
  /** Removes the up next item at `index` (0 is the first up next item). */
  removeUpNext: (index: number) => Promise<void>;
  moveUpNext: (from: number, to: number) => Promise<void>;
  clearUpNext: () => Promise<void>;
  /** Plays the entry at `index` of the list as the queue shows it: up next first, then the rest. */
  jumpTo: (index: number) => Promise<void>;
}

export type PlayerStoreState = PlayerData & PlayerActions;

/** What the seek bar needs from `useSeekBar`: the time to show and the gestures to forward. */
export interface SeekBarBinding {
  shownMs: number;
  beginDrag: (fraction: number) => void;
  dragTo: (fraction: number) => void;
  /** Aborts the drag with no seek. */
  cancelDrag: () => void;
  /** Seeks once to the dragged-to position. */
  release: () => void;
  step: (direction: 1 | -1) => void;
  /** Seeks to a fraction of the track (Home is 0, End is 1). */
  jumpTo: (fraction: number) => void;
}

/** Source of the current time in ms; injectable so tests control it. */
export type Clock = () => number;

/** A seek that was sent but not yet confirmed by a position event. */
export interface PendingSeek {
  targetMs: number;
  sentAt: number;
}
