import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/TauriBridge", () => ({
  TauriBridge: { invoke: vi.fn(), listen: vi.fn() },
}));

import { PLAYLIST_LABELS } from "../../constants/labels";
import { TauriBridge } from "../../services/TauriBridge";
import { usePlaylistStore } from "../../state/usePlaylistStore";
import { useUiStore } from "../../state/useUiStore";
import { SidebarPlaylists } from "../SidebarPlaylists";

const bridge = vi.mocked(TauriBridge);

describe("SidebarPlaylists", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    bridge.invoke.mockResolvedValue({ id: 9, name: "x", track_ids: [], position: 0 });
    useUiStore.setState({ view: "all", playlistId: null, artist: null, query: "" });
    usePlaylistStore.setState({
      playlists: [
        { id: 1, name: "Road", track_ids: [1, 2], position: 0 },
        { id: 2, name: "مسیر", track_ids: [], position: 1 },
        { id: 3, name: "Gym", track_ids: [], position: 2 },
      ],
    });
  });
  afterEach(cleanup);

  it("lists the playlists under the heading, each with an auto-direction name", () => {
    render(<SidebarPlaylists />);

    expect(screen.getByText(PLAYLIST_LABELS.list)).toBeTruthy();
    const names = screen.getAllByRole("button", { name: /Road|مسیر|Gym/ });
    expect(names.map((button) => button.textContent)).toEqual(["Road", "مسیر", "Gym"]);
    expect(screen.getByText("مسیر").getAttribute("dir")).toBe("auto");
  });

  it("opens a playlist's view and marks it as the current page", () => {
    const { rerender } = render(<SidebarPlaylists />);

    fireEvent.click(screen.getByRole("button", { name: "Gym" }));
    rerender(<SidebarPlaylists />);

    expect(useUiStore.getState().view).toBe("playlist");
    expect(useUiStore.getState().playlistId).toBe(3);
    expect(screen.getByRole("button", { name: "Gym" }).getAttribute("aria-current")).toBe("page");
    expect(screen.getByRole("button", { name: "Road" }).getAttribute("aria-current")).toBeNull();
  });

  it("says so when there are no playlists", () => {
    usePlaylistStore.setState({ playlists: [] });
    render(<SidebarPlaylists />);

    expect(screen.getByText(PLAYLIST_LABELS.none)).toBeTruthy();
  });

  it("opens the name field from the + button, and Esc puts it away", () => {
    render(<SidebarPlaylists />);

    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.newPlaylist }));
    const field = screen.getByRole("textbox", { name: PLAYLIST_LABELS.nameLabel });
    fireEvent.keyDown(field, { key: "Escape" });

    expect(screen.queryByRole("textbox")).toBeNull();
    expect(bridge.invoke).not.toHaveBeenCalled();
  });

  it("creates a playlist from the field and closes it", async () => {
    render(<SidebarPlaylists />);

    fireEvent.click(screen.getByRole("button", { name: PLAYLIST_LABELS.newPlaylist }));
    const field = screen.getByRole("textbox", { name: PLAYLIST_LABELS.nameLabel });
    fireEvent.change(field, { target: { value: "Night" } });
    fireEvent.keyDown(field, { key: "Enter" });

    await waitFor(() => expect(screen.queryByRole("textbox")).toBeNull());
    expect(bridge.invoke).toHaveBeenCalledWith("create_playlist", { name: "Night" });
  });

  it("moves a playlist with Alt+Down through move_playlist and announces it", async () => {
    render(<SidebarPlaylists />);

    fireEvent.keyDown(screen.getByRole("button", { name: "Road" }), {
      key: "ArrowDown",
      altKey: true,
    });

    expect(bridge.invoke).toHaveBeenCalledWith("move_playlist", { from: 0, to: 1 });
    expect((await screen.findByRole("status")).textContent).toBe(PLAYLIST_LABELS.moved(0, 1, 3));
  });

  it("gives every row a grip for pointer dragging, and uses no HTML5 drag and drop", () => {
    render(<SidebarPlaylists />);

    expect(document.querySelectorAll(".pl-row__grip")).toHaveLength(3);
    expect(document.querySelector("[draggable]")).toBeNull();
  });
});
