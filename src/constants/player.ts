import type { PlayerState } from "../types/generated/PlayerState";
import type { QueueSnapshot } from "../types/generated/QueueSnapshot";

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

/** Arrow keys on the focused seek bar move the position by this much (FR-008-4). */
export const SEEK_STEP_MS = 5_000;

/** After a seek, the bar keeps showing the target for at most this long if no matching position event arrives. */
export const SEEK_HOLD_TIMEOUT_MS = 1_500;

/** A position event counts as "arrived at the seek target" when it is at or after the target by no more than this. */
export const SEEK_SETTLE_WINDOW_MS = 1_000;

/** The redraw that ends a hold waits this much longer, so it never fires before the hold has expired. */
export const SEEK_HOLD_REDRAW_MARGIN_MS = 50;

/** Arrow keys on the seek bar and the direction each one seeks in. */
export const SEEK_KEY_DIRECTION = {
  ArrowRight: 1,
  ArrowUp: 1,
  ArrowLeft: -1,
  ArrowDown: -1,
} as const;

/** Home and End on the seek bar and the fraction of the track each one seeks to. */
export const SEEK_KEY_FRACTION = { Home: 0, End: 1 } as const;

/** Volume moves by this much per wheel notch or Ctrl+Up/Down (FR-008-4). */
export const VOLUME_STEP = 5;

/** Wheel travel in px that makes one volume step; a mouse notch (50 to 100 px) is one step, a touchpad swipe adds up. */
export const WHEEL_NOTCH_PX = 50;

/** Wheel events measured in lines or pages are converted to px with these. */
export const WHEEL_LINE_PX = 40;
export const WHEEL_PAGE_PX = 800;

export const VOLUME_MIN = 0;
export const VOLUME_MAX = 100;

/** What the drawer shows before the first queue snapshot arrives. */
export const EMPTY_QUEUE_SNAPSHOT: QueueSnapshot = {
  current: null,
  up_next: [],
  then: [],
  then_total: 0,
};

export const SECONDS_PER_MINUTE = 60;
export const SECONDS_PER_HOUR = 3_600;
