import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../TauriBridge", () => ({
  TauriBridge: { invoke: vi.fn().mockResolvedValue(undefined), listen: vi.fn() },
}));

import { PLAYLISTS_CHANGED } from "../../constants/events";
import { PlaylistService } from "../PlaylistService";
import { TauriBridge } from "../TauriBridge";

const bridge = vi.mocked(TauriBridge);

describe("PlaylistService", () => {
  beforeEach(() => vi.clearAllMocks());

  it.each([
    ["toggle_like", () => PlaylistService.toggleLike(4), { id: 4 }],
    ["list_playlists", () => PlaylistService.list(), undefined],
    ["create_playlist", () => PlaylistService.create("Road"), { name: "Road" }],
    ["rename_playlist", () => PlaylistService.rename(2, "Gym"), { id: 2, name: "Gym" }],
    ["delete_playlist", () => PlaylistService.delete(2), { id: 2 }],
    [
      "add_to_playlist",
      () => PlaylistService.add(2, [1, 3], true),
      { playlist_id: 2, ids: [1, 3], allow_duplicates: true },
    ],
    ["remove_from_playlist", () => PlaylistService.removeAt(2, 5), { playlist_id: 2, index: 5 }],
    [
      "move_in_playlist",
      () => PlaylistService.moveItem(2, 0, 3),
      { playlist_id: 2, from: 0, to: 3 },
    ],
    ["move_playlist", () => PlaylistService.movePlaylist(1, 0), { from: 1, to: 0 }],
  ])("%s invokes the command with snake_case args", async (command, call, args) => {
    await call();

    if (args === undefined) {
      expect(bridge.invoke).toHaveBeenCalledWith(command);
    } else {
      expect(bridge.invoke).toHaveBeenCalledWith(command, args);
    }
  });

  it("listens to playlists:changed", async () => {
    const handler = vi.fn();
    await PlaylistService.onChanged(handler);

    expect(bridge.listen).toHaveBeenCalledWith(PLAYLISTS_CHANGED, handler);
  });
});
