import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../PlayerService", () => ({
  PlayerService: { playContext: vi.fn(), setShuffle: vi.fn(), togglePlay: vi.fn() },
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
