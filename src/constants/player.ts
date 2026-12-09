import type { PlayerState } from "../types/generated/PlayerState";

/** What the player shows before the core reports anything: nothing loaded, stopped. */
export const IDLE_PLAYER_STATE: PlayerState = {
  current: null,
  playing: false,
  position_ms: 0,
  duration_ms: 0,
  volume: 100,
  muted: false,
  shuffle: false,
  repeat: "Off",
  context_label: null,
};
