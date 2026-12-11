import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/TauriBridge", () => ({
  TauriBridge: { invoke: vi.fn(), listen: vi.fn() },
}));
vi.mock("../../services/PlayerService", () => ({
  PlayerService: {
    playContext: vi.fn(),
    setShuffle: vi.fn(),
    togglePlay: vi.fn(),
    togglePlayInContext: vi.fn(),
  },
}));

import { PLAYLIST_LABELS, VIEW_HEADER_LABELS } from "../../constants/labels";
import { IDLE_PLAYER_STATE } from "../../constants/player";
import { PlayerService } from "../../services/PlayerService";
import { TauriBridge } from "../../services/TauriBridge";
import { usePlayerStore } from "../../state/usePlayerStore";
import { useUiStore } from "../../state/useUiStore";
import type { PlayContext } from "../../types/generated/PlayContext";
import type { Playlist } from "../../types/generated/Playlist";
import { PlaylistHeaderActions } from "../PlaylistHeaderActions";

const bridge = vi.mocked(TauriBridge);
const player = vi.mocked(PlayerService);

const PLAYLIST: Playlist = { id: 4, name: "مسیر", track_ids: [3, 1], position: 0 };
const CONTEXT: PlayContext = { kind: { Playlist: { id: 4 } }, label: "مسیر", track_ids: [3, 1] };

function open(playlist: Playlist = PLAYLIST, context: PlayContext = CONTEXT) {
  render(<PlaylistHeaderActions playlist={playlist} context={context} />);
}

describe("PlaylistHeaderActions", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    bridge.invoke.mockResolvedValue(undefined);
    player.playContext.mockResolvedValue(IDLE_PLAYER_STATE);
    player.setShuffle.mockResolvedValue(IDLE_PLAYER_STATE);
    usePlayerStore.setState({ player: IDLE_PLAYER_STATE });
    useUiStore.setState({ view: "playlist", playlistId: 4, toast: null });
  });
  afterEach(cleanup);

  it("plays the playlist in order from its first track", async () => {
    open();

    fireEvent.click(screen.getByRole("button", { name: VIEW_HEADER_LABELS.play }));

    await waitFor(() => expect(player.playContext).toHaveBeenCalledWith(CONTEXT, 3));
  });

  it("shuffles the playlist with a Playlist context", async () => {
    open();

    fireEvent.click(screen.getByRole("button", { name: VIEW_HEADER_LABELS.shuffle }));

    await waitFor(() => expect(player.setShuffle).toHaveBeenCalledWith(true));
    expect(player.playContext.mock.calls[0][0].kind).toEqual({ Playlist: { id: 4 } });
  });

  it("renames in place: the field starts with the name, validates like a new name, and saves trimmed", async () => {
    open();

    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.rename }));
    const field = screen.getByRole("textbox", { name: PLAYLIST_LABELS.nameLabel });
    expect((field as HTMLInputElement).value).toBe("مسیر");
    fireEvent.change(field, { target: { value: "   " } });
    expect(
      screen.getByRole("button", { name: PLAYLIST_LABELS.save }).hasAttribute("disabled"),
    ).toBe(true);
    fireEvent.change(field, { target: { value: "  سفر  " } });
    fireEvent.keyDown(field, { key: "Enter" });

    await waitFor(() =>
      expect(bridge.invoke).toHaveBeenCalledWith("rename_playlist", { id: 4, name: "سفر" }),
    );
    await waitFor(() => expect(screen.queryByRole("textbox")).toBeNull());
  });

  it("cancels a rename with Escape and keeps the name", () => {
    open();
    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.rename }));

    fireEvent.keyDown(screen.getByRole("textbox"), { key: "Escape" });

    expect(screen.queryByRole("textbox")).toBeNull();
    expect(bridge.invoke).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: PLAYLIST_LABELS.rename }),
    );
  });

  it("asks before deleting and leaves the playlist alone when cancelled", () => {
    open();

    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.delete }));

    expect(screen.getByText(PLAYLIST_LABELS.confirmDelete("مسیر"))).toBeTruthy();
    expect(PLAYLIST_LABELS.confirmDelete("Road")).toBe("Delete Road? Tracks stay in your library.");
    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.no }));
    expect(bridge.invoke).not.toHaveBeenCalled();
    expect(useUiStore.getState().view).toBe("playlist");
  });

  it("deletes after confirming, then opens All tracks", async () => {
    open();
    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.delete }));

    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.yes }));

    await waitFor(() => expect(useUiStore.getState().view).toBe("all"));
    expect(bridge.invoke).toHaveBeenCalledWith("delete_playlist", { id: 4 });
  });

  it("stays on the playlist and says why when the delete fails", async () => {
    bridge.invoke.mockRejectedValue({ kind: "Internal", message: "disk full" });
    open();
    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.delete }));

    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.yes }));

    await waitFor(() => expect(useUiStore.getState().toast).not.toBeNull());
    expect(useUiStore.getState().view).toBe("playlist");
  });
});
