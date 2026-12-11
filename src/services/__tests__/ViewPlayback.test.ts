import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../PlayerService", () => ({
  PlayerService: {
    playContext: vi.fn(),
    setShuffle: vi.fn(),
    togglePlay: vi.fn(),
    togglePlayInContext: vi.fn(),
  },
}));

import { IDLE_PLAYER_STATE } from "../../constants/player";
import { usePlayerStore } from "../../state/usePlayerStore";
import type { PlayContext } from "../../types/generated/PlayContext";
import { PlayerService } from "../PlayerService";
import { ViewPlayback } from "../ViewPlayback";

const context: PlayContext = { kind: "All", label: "All tracks", track_ids: [10, 20, 30, 40] };

describe("ViewPlayback.shuffle", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.mocked(PlayerService.setShuffle).mockResolvedValue(IDLE_PLAYER_STATE);
    vi.mocked(PlayerService.playContext).mockResolvedValue(IDLE_PLAYER_STATE);
    usePlayerStore.setState({ player: IDLE_PLAYER_STATE });
  });

  it("turns shuffle on and starts from the row the random source picks", async () => {
    await ViewPlayback.shuffle(context, () => 0.6);

    expect(PlayerService.setShuffle).toHaveBeenCalledWith(true);
    expect(PlayerService.playContext).toHaveBeenCalledWith(context, 30);
  });

  it("can start from the last row, and never reads past it", async () => {
    await ViewPlayback.shuffle(context, () => 0.999999);

    expect(PlayerService.playContext).toHaveBeenCalledWith(context, 40);
  });
});

describe("ViewPlayback.playFromFirst (FR-006-2: plays the view in order)", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.mocked(PlayerService.setShuffle).mockResolvedValue(IDLE_PLAYER_STATE);
    vi.mocked(PlayerService.playContext).mockResolvedValue(IDLE_PLAYER_STATE);
  });

  it("turns shuffle off first when an earlier Shuffle left it on", async () => {
    usePlayerStore.setState({ player: { ...IDLE_PLAYER_STATE, shuffle: true } });

    await ViewPlayback.playFromFirst(context);

    expect(PlayerService.setShuffle).toHaveBeenCalledWith(false);
    expect(vi.mocked(PlayerService.setShuffle).mock.invocationCallOrder[0]).toBeLessThan(
      vi.mocked(PlayerService.playContext).mock.invocationCallOrder[0],
    );
    expect(PlayerService.playContext).toHaveBeenCalledWith(context, 10);
  });

  it("leaves the player alone when shuffle is already off", async () => {
    usePlayerStore.setState({ player: { ...IDLE_PLAYER_STATE, shuffle: false } });

    await ViewPlayback.playFromFirst(context);

    expect(PlayerService.setShuffle).not.toHaveBeenCalled();
    expect(PlayerService.playContext).toHaveBeenCalledWith(context, 10);
  });
});
