import { create } from "zustand";

import { IDLE_PLAYER_STATE } from "../constants/player";
import { PlayerService } from "../services/PlayerService";
import type { PlayerState } from "../types/generated/PlayerState";
import type { QueueSnapshot } from "../types/generated/QueueSnapshot";
import type { PlayerStoreState } from "../types/player";
import { errorMessage } from "../utils/errorMessage";
import { useUiStore } from "./useUiStore";

/** Resolves to the unsubscribe function; set while started, so a second `start()` shares it. */
let started: Promise<() => void> | null = null;

export const usePlayerStore = create<PlayerStoreState>((set, get) => {
  /** Applies a command's answer; a failed command shows its message as a toast. */
  async function run(command: () => Promise<PlayerState>): Promise<void> {
    try {
      confirm(await command());
    } catch (failure) {
      useUiStore.getState().showToast(errorMessage(failure));
    }
  }

  /** Applies a queue command's answer the same way. */
  async function runQueue(command: () => Promise<QueueSnapshot>): Promise<void> {
    try {
      set({ queue: await command() });
    } catch (failure) {
      useUiStore.getState().showToast(errorMessage(failure));
    }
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
      PlayerService.onState((player) => apply(() => confirm(player))),
      PlayerService.onPosition(({ position_ms }) =>
        apply(() => set((state) => ({ player: { ...state.player, position_ms } }))),
      ),
      PlayerService.onQueue((queue) => apply(() => set({ queue }))),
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
    pendingVolume: null,

    start: () => {
      started ??= subscribeAndLoad().catch((failure: unknown) => {
        started = null;
        throw failure;
      });
      return started;
    },

    playContext: (context, start) => run(() => PlayerService.playContext(context, start)),
    togglePlay: () => run(() => PlayerService.togglePlay()),
    seek: (positionMs) => run(() => PlayerService.seek(positionMs)),
    next: () => run(() => PlayerService.next()),
    previous: () => run(() => PlayerService.previous()),
    setShuffle: (shuffle) => run(() => PlayerService.setShuffle(shuffle)),
    cycleRepeat: () => run(() => PlayerService.cycleRepeat()),
    requestedVolume: () => get().pendingVolume ?? get().player.volume,
    setVolume: async (volume) => {
      set({ pendingVolume: volume });
      await run(() => PlayerService.setVolume(volume));
      // A failed command leaves nothing to wait for.
      set((state) => (state.pendingVolume === volume ? { pendingVolume: null } : state));
    },
    toggleMute: () => run(() => PlayerService.toggleMute()),
    removeUpNext: (index) => runQueue(() => PlayerService.removeUpNext(index)),
    moveUpNext: (from, to) => runQueue(() => PlayerService.moveUpNext(from, to)),
    clearUpNext: () => runQueue(() => PlayerService.clearUpNext()),
    jumpTo: (index) => runQueue(() => PlayerService.jumpTo(index)),
  };
});
