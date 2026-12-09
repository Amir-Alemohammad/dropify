import type { PlayContext } from "./generated/PlayContext";
import type { PlayerState } from "./generated/PlayerState";
import type { QueueSnapshot } from "./generated/QueueSnapshot";

export interface PlayerData {
  player: PlayerState;
  /** Null until the first queue snapshot arrives. */
  queue: QueueSnapshot | null;
}

export interface PlayerActions {
  /** Loads the player state and queue, then follows the core's events; resolves to the unsubscribe function. */
  start: () => Promise<() => void>;
  playContext: (context: PlayContext, start: number) => Promise<void>;
  togglePlay: () => Promise<void>;
  next: () => Promise<void>;
  previous: () => Promise<void>;
  setShuffle: (shuffle: boolean) => Promise<void>;
  cycleRepeat: () => Promise<void>;
}

export type PlayerStoreState = PlayerData & PlayerActions;
