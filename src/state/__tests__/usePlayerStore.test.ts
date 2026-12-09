import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlayerService", () => ({
  PlayerService: {
    setVolume: vi.fn(),
    getPlayerState: vi.fn(),
    getQueue: vi.fn(),
    onState: vi.fn(),
    onPosition: vi.fn(),
    onQueue: vi.fn(),
    onError: vi.fn(),
  },
}));

import { IDLE_PLAYER_STATE } from "../../constants/player";
import { PlayerService } from "../../services/PlayerService";
import type { PlayerState } from "../../types/generated/PlayerState";
import type { QueueSnapshot } from "../../types/generated/QueueSnapshot";
import { useUiStore } from "../useUiStore";
import { usePlayerStore } from "../usePlayerStore";

const service = vi.mocked(PlayerService);
const playing: PlayerState = { ...IDLE_PLAYER_STATE, current: 1, playing: true, position_ms: 5 };
const queue: QueueSnapshot = { current: 1, up_next: [2], then: [3], then_total: 1 };

function captureSubscriptions() {
  const handlers: Record<string, (payload: never) => void> = {};
  const unsubscribe = vi.fn();
  const subscribe = (name: string) => async (handler: (payload: never) => void) => {
    handlers[name] = handler;
    return unsubscribe;
  };
  service.onState.mockImplementation(subscribe("state"));
  service.onPosition.mockImplementation(subscribe("position"));
  service.onQueue.mockImplementation(subscribe("queue"));
  service.onError.mockImplementation(subscribe("error"));
  return { handlers, unsubscribe };
}

describe("usePlayerStore", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    usePlayerStore.setState({ player: IDLE_PLAYER_STATE, queue: null, pendingVolume: null });
    useUiStore.setState({ toast: null });
  });

  it("loads the snapshot on start and follows state, position, queue and error events", async () => {
    const { handlers, unsubscribe } = captureSubscriptions();
    service.getPlayerState.mockResolvedValue(playing);
    service.getQueue.mockResolvedValue(queue);

    const stop = await usePlayerStore.getState().start();
    expect(usePlayerStore.getState().player.current).toBe(1);
    expect(usePlayerStore.getState().queue).toEqual(queue);

    handlers.position({ position_ms: 900 } as never);
    expect(usePlayerStore.getState().player.position_ms).toBe(900);
    handlers.state({ ...playing, playing: false } as never);
    expect(usePlayerStore.getState().player.playing).toBe(false);
    handlers.queue({ ...queue, up_next: [] } as never);
    expect(usePlayerStore.getState().queue?.up_next).toEqual([]);
    handlers.error({ track_id: 1, message: "Couldn't play A: bad" } as never);
    expect(useUiStore.getState().toast?.text).toBe("Couldn't play A: bad");

    stop();
    expect(unsubscribe).toHaveBeenCalledTimes(4);
  });

  it("is idempotent: a second start shares the first", async () => {
    captureSubscriptions();
    service.getPlayerState.mockResolvedValue(playing);
    service.getQueue.mockResolvedValue(queue);

    const first = usePlayerStore.getState().start();
    const second = usePlayerStore.getState().start();
    expect(second).toBe(first);
    (await first)();
    expect(service.onState).toHaveBeenCalledTimes(1);
  });

  it("removes its listeners when the initial load fails, and can start again", async () => {
    const { unsubscribe } = captureSubscriptions();
    service.getPlayerState.mockRejectedValueOnce({ code: "internal", message: "boom" });
    service.getQueue.mockResolvedValue(queue);

    await expect(usePlayerStore.getState().start()).rejects.toBeDefined();
    expect(unsubscribe).toHaveBeenCalledTimes(4);

    service.getPlayerState.mockResolvedValue(playing);
    const stop = await usePlayerStore.getState().start();
    expect(usePlayerStore.getState().player.current).toBe(1);
    stop();
  });

  it("keeps events that arrive while the snapshot loads and replays them on top", async () => {
    const { handlers } = captureSubscriptions();
    let release: (state: PlayerState) => void = () => {};
    service.getPlayerState.mockReturnValue(new Promise((resolve) => (release = resolve)));
    service.getQueue.mockResolvedValue(queue);

    const started = usePlayerStore.getState().start();
    await vi.waitFor(() => expect(handlers.state).toBeDefined());
    await vi.waitFor(() => expect(handlers.error).toBeDefined());
    handlers.state({ ...playing, current: 9 } as never);
    handlers.position({ position_ms: 700 } as never);
    handlers.queue({ ...queue, current: 9 } as never);
    expect(usePlayerStore.getState().player.current).toBeNull();

    release(playing);
    (await started)();

    const state = usePlayerStore.getState();
    expect(state.player.current).toBe(9);
    expect(state.player.position_ms).toBe(700);
    expect(state.queue?.current).toBe(9);
  });

  describe("requested volume", () => {
    it("steps start from the pending volume until the core confirms it", async () => {
      service.setVolume.mockReturnValue(new Promise(() => {}));
      const store = usePlayerStore.getState();
      void store.setVolume(55);
      expect(usePlayerStore.getState().requestedVolume()).toBe(55);
      expect(usePlayerStore.getState().pendingVolume).toBe(55);
    });

    it("is cleared when player:state reports that volume", async () => {
      const { handlers } = captureSubscriptions();
      service.getPlayerState.mockResolvedValue(IDLE_PLAYER_STATE);
      service.getQueue.mockResolvedValue(queue);
      await usePlayerStore.getState().start();
      service.setVolume.mockReturnValue(new Promise(() => {}));

      void usePlayerStore.getState().setVolume(55);
      void usePlayerStore.getState().setVolume(60);
      handlers.state({ ...IDLE_PLAYER_STATE, volume: 55 } as never);
      expect(usePlayerStore.getState().pendingVolume).toBe(60);
      handlers.state({ ...IDLE_PLAYER_STATE, volume: 60 } as never);
      expect(usePlayerStore.getState().pendingVolume).toBeNull();
      expect(usePlayerStore.getState().requestedVolume()).toBe(60);
    });

    it("is dropped when the command fails", async () => {
      service.setVolume.mockRejectedValue(new Error("no device"));
      await usePlayerStore.getState().setVolume(55);
      expect(usePlayerStore.getState().pendingVolume).toBeNull();
    });
  });
});
