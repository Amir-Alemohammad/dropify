import { create } from "zustand";

import { IDLE_PLAYER_STATE } from "../constants/player";
import { EventSequence } from "../services/EventSequence";
import { LatestValueSender } from "../services/LatestValueSender";
import { PlayerService } from "../services/PlayerService";
import type { PlayerState } from "../types/generated/PlayerState";
import type { QueueSnapshot } from "../types/generated/QueueSnapshot";
import type { PlayerStoreState } from "../types/player";
import { errorMessage } from "../utils/errorMessage";
import { useUiStore } from "./useUiStore";

/** Resolves to the unsubscribe function; set while started, so a second `start()` shares it. */
let started: Promise<() => void> | null = null;

export const usePlayerStore = create<PlayerStoreState>((set, get) => {
  const events = new EventSequence();
  const volumeSender = new LatestValueSender<number>(sendVolume);

  /** Applies a command's answer unless a newer event overtook it; a failed command shows its message as a toast and returns false. */
  async function attempt(command: () => Promise<PlayerState>): Promise<boolean> {
    const mark = events.mark("state");
    try {
      const player = await command();
      if (events.isCurrent("state", mark)) {
        confirm(player);
      }
      return true;
    } catch (failure) {
      useUiStore.getState().showToast(errorMessage(failure));
      return false;
    }
  }

  async function run(command: () => Promise<PlayerState>): Promise<void> {
    await attempt(command);
  }

  /** Applies a queue command's answer the same way. */
  async function runQueue(command: () => Promise<QueueSnapshot>): Promise<void> {
    const mark = events.mark("queue");
    try {
      const queue = await command();
      if (events.isCurrent("queue", mark)) {
        set({ queue });
      }
    } catch (failure) {
      useUiStore.getState().showToast(errorMessage(failure));
    }
  }

  async function sendVolume(volume: number): Promise<void> {
    await run(() => PlayerService.setVolume(volume));
    // A failed command leaves nothing to wait for.
    set((state) => (state.pendingVolume === volume ? { pendingVolume: null } : state));
  }

  /** Takes the core's state; a pending volume it has caught up with is done. */
  function confirm(player: PlayerState): void {
    set((state) => ({
      player,
      pendingVolume: state.pendingVolume === player.volume ? null : state.pendingVolume,
    }));
  }

  /** Events that arrive while the snapshot loads are held back, then replayed in order on top of it. */
  async function subscribeAndLoad(): Promise<() => void> {
    let loading = true;
    const held: Array<() => void> = [];
    const apply = (change: () => void) => (loading ? held.push(change) : change());

    const unsubscribers = await Promise.all([
      PlayerService.onState((player) => {
        events.arrived("state");
        apply(() => confirm(player));
      }),
      PlayerService.onPosition(({ position_ms }) =>
        apply(() => set((state) => ({ player: { ...state.player, position_ms } }))),
      ),
      PlayerService.onQueue((queue) => {
        events.arrived("queue");
        apply(() => set({ queue }));
      }),
      PlayerService.onError(({ message }) => useUiStore.getState().showToast(message)),
    ]);
    const unsubscribeAll = () => unsubscribers.forEach((unsubscribe) => unsubscribe());
    try {
      const [player, queue] = await Promise.all([
        PlayerService.getPlayerState(),
        PlayerService.getQueue(),
      ]);
      set({ player, queue });
      loading = false;
      held.forEach((change) => change());
    } catch (failure) {
      unsubscribeAll();
      throw failure;
    }
    return () => {
      started = null;
      unsubscribeAll();
    };
  }

  return {
    player: IDLE_PLAYER_STATE,
    queue: null,
    source: null,
    pendingVolume: null,

    start: () => {
      started ??= subscribeAndLoad().catch((failure: unknown) => {
        started = null;
        throw failure;
      });
      return started;
    },

    playContext: async (context, start) => {
      // Remembered only once the core accepted the context, so a failed play leaves the old source.
      if (await attempt(() => PlayerService.playContext(context, start))) {
        set({ source: context.kind });
      }
    },
    togglePlay: () => run(() => PlayerService.togglePlay()),
    togglePlayInContext: (context) => run(() => PlayerService.togglePlayInContext(context)),
    seek: (positionMs) => run(() => PlayerService.seek(positionMs)),
    next: () => run(() => PlayerService.next()),
    previous: () => run(() => PlayerService.previous()),
    setShuffle: (shuffle) => run(() => PlayerService.setShuffle(shuffle)),
    cycleRepeat: () => run(() => PlayerService.cycleRepeat()),
    requestedVolume: () => get().pendingVolume ?? get().player.volume,
    setVolume: async (volume) => {
      set({ pendingVolume: volume });
      await volumeSender.submit(volume);
    },
    toggleMute: () => run(() => PlayerService.toggleMute()),
    removeUpNext: (index) => runQueue(() => PlayerService.removeUpNext(index)),
    moveUpNext: (from, to) => runQueue(() => PlayerService.moveUpNext(from, to)),
    clearUpNext: () => runQueue(() => PlayerService.clearUpNext()),
    jumpTo: (index) => runQueue(() => PlayerService.jumpTo(index)),
  };
});
