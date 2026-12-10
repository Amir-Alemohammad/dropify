import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/TauriBridge", () => ({
  TauriBridge: { invoke: vi.fn(), listen: vi.fn() },
}));

import { PLAYLIST_LABELS } from "../../constants/labels";
import { TauriBridge } from "../../services/TauriBridge";
import { usePlaylistStore } from "../../state/usePlaylistStore";
import { useUiStore } from "../../state/useUiStore";
import { PlaylistPickerMenu } from "../PlaylistPickerMenu";

const bridge = vi.mocked(TauriBridge);

function open(ids: number[]) {
  const onClose = vi.fn();
  render(<PlaylistPickerMenu ids={ids} origin={{ x: 5, y: 5, opener: null }} onClose={onClose} />);
  return { onClose };
}

describe("PlaylistPickerMenu", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    bridge.invoke.mockResolvedValue({ added: 1, skipped_duplicates: 0 });
    useUiStore.setState({ toast: null });
    usePlaylistStore.setState({
      playlists: [
        { id: 1, name: "Road", track_ids: [7], position: 0 },
        { id: 2, name: "مسیر", track_ids: [], position: 1 },
      ],
    });
  });
  afterEach(cleanup);

  it("lists the playlists then New playlist…, in a keyboard-reachable menu", () => {
    open([9]);

    expect(screen.getAllByRole("menuitem").map((item) => item.textContent)).toEqual([
      "Road",
      "مسیر",
      PLAYLIST_LABELS.newPlaylistItem,
    ]);
    expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Road" }));
  });

  it("adds a track that is not there yet, without duplicates allowed, and toasts", async () => {
    const { onClose } = open([9]);

    fireEvent.click(screen.getByRole("menuitem", { name: "Road" }));

    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(bridge.invoke).toHaveBeenCalledWith("add_to_playlist", {
      playlist_id: 1,
      ids: [9],
      allow_duplicates: false,
    });
    expect(useUiStore.getState().toast?.text).toBe("Added 1 to Road");
  });

  it("asks before adding a single track the playlist already has", () => {
    open([7]);

    fireEvent.click(screen.getByRole("menuitem", { name: "Road" }));

    expect(screen.getByRole("alertdialog", { name: "Already in Road. Add again?" })).toBeTruthy();
    expect(bridge.invoke).not.toHaveBeenCalled();
  });

  it("Yes adds it again with allow_duplicates, No adds nothing", async () => {
    const { onClose } = open([7]);
    fireEvent.click(screen.getByRole("menuitem", { name: "Road" }));
    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.yes }));

    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(bridge.invoke).toHaveBeenCalledWith("add_to_playlist", {
      playlist_id: 1,
      ids: [7],
      allow_duplicates: true,
    });
  });

  it("answering No closes without adding", () => {
    const { onClose } = open([7]);
    fireEvent.click(screen.getByRole("menuitem", { name: "Road" }));

    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.no }));

    expect(onClose).toHaveBeenCalled();
    expect(bridge.invoke).not.toHaveBeenCalled();
  });

  it("several tracks skip duplicates without asking and the toast counts them", async () => {
    bridge.invoke.mockResolvedValue({ added: 2, skipped_duplicates: 1 });
    const { onClose } = open([7, 8, 9]);

    fireEvent.click(screen.getByRole("menuitem", { name: "Road" }));

    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(bridge.invoke).toHaveBeenCalledWith("add_to_playlist", {
      playlist_id: 1,
      ids: [7, 8, 9],
      allow_duplicates: false,
    });
    expect(useUiStore.getState().toast?.text).toBe("Added 2 to Road (1 already there)");
  });

  it("New playlist… creates the playlist and adds the tracks to it", async () => {
    bridge.invoke.mockImplementation(async (command: string) =>
      command === "create_playlist"
        ? { id: 3, name: "Gym", track_ids: [], position: 2 }
        : { added: 2, skipped_duplicates: 0 },
    );
    const { onClose } = open([8, 9]);

    fireEvent.click(screen.getByRole("menuitem", { name: PLAYLIST_LABELS.newPlaylistItem }));
    const field = screen.getByRole("textbox", { name: PLAYLIST_LABELS.nameLabel });
    fireEvent.change(field, { target: { value: "Gym" } });
    fireEvent.keyDown(field, { key: "Enter" });

    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(bridge.invoke).toHaveBeenCalledWith("create_playlist", { name: "Gym" });
    expect(bridge.invoke).toHaveBeenCalledWith("add_to_playlist", {
      playlist_id: 3,
      ids: [8, 9],
      allow_duplicates: false,
    });
    expect(useUiStore.getState().toast?.text).toBe("Added 2 to Gym");
  });

  it("a failed add becomes a toast, not an unhandled rejection", async () => {
    bridge.invoke.mockRejectedValue({ code: "not_found", message: "Playlist is gone" });
    const { onClose } = open([9]);

    fireEvent.click(screen.getByRole("menuitem", { name: "Road" }));

    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(useUiStore.getState().toast?.text).toBe("Playlist is gone");
  });
});
