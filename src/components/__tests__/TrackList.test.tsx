import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlayerService", () => ({
  PlayerService: { playNext: vi.fn(), enqueue: vi.fn() },
}));
vi.mock("../../services/TagService", () => ({ TagService: { details: vi.fn() } }));
vi.mock("../../services/LibraryService", () => ({ LibraryService: { showInFolder: vi.fn() } }));

import { VIRTUALIZE_ABOVE } from "../../constants/views";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import { IDLE_PLAYER_STATE } from "../../constants/player";
import { CONTEXT_MENU_LABELS, TRACK_ROW_LABELS } from "../../constants/labels";
import { LibraryService } from "../../services/LibraryService";
import { Selection } from "../../services/library/Selection";
import { TagService } from "../../services/TagService";
import { PlayerService } from "../../services/PlayerService";
import { usePlayerStore } from "../../state/usePlayerStore";
import { useSelectionStore } from "../../state/useSelectionStore";
import { TrackList } from "../TrackList";

const tracksOf = (count: number) => Array.from({ length: count }, (_, i) => makeTrack(i + 1));

function renderList(count: number) {
  const onPlay = vi.fn();
  render(<TrackList tracks={tracksOf(count)} onPlay={onPlay} onOpenArtist={vi.fn()} />);
  return { onPlay };
}

describe("TrackList", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.mocked(PlayerService.playNext).mockResolvedValue({} as never);
    vi.mocked(PlayerService.enqueue).mockResolvedValue({} as never);
    vi.mocked(LibraryService.showInFolder).mockResolvedValue();
    usePlayerStore.setState({ player: IDLE_PLAYER_STATE });
    useSelectionStore.setState({ selection: Selection.empty() });
  });
  afterEach(cleanup);

  it("renders every row up to the virtualization limit", () => {
    renderList(VIRTUALIZE_ABOVE);

    expect(document.querySelectorAll(".row.track")).toHaveLength(VIRTUALIZE_ABOVE);
  });

  it("renders only a window of rows above the limit", () => {
    renderList(VIRTUALIZE_ABOVE + 1);

    const rendered = document.querySelectorAll(".row.track").length;
    expect(rendered).toBeGreaterThan(0);
    expect(rendered).toBeLessThan(VIRTUALIZE_ABOVE + 1);
  });

  it("numbers rows from 1", () => {
    renderList(3);

    expect(screen.getAllByText(/^[123]$/).map((cell) => cell.textContent)).toEqual(["1", "2", "3"]);
  });

  it("marks only the current track and reports clicks", () => {
    usePlayerStore.setState({ player: { ...IDLE_PLAYER_STATE, current: 2, playing: true } });
    const { onPlay } = renderList(3);

    expect(document.querySelectorAll(".row.is-current")).toHaveLength(1);
    fireEvent.click(screen.getByText("Title 3"));
    expect(onPlay).toHaveBeenCalledWith(expect.objectContaining({ id: 3 }));
  });

  describe("semantics and keyboard", () => {
    const options = () => screen.getAllByRole("option");

    it("is a multi-select listbox of options", () => {
      renderList(3);

      expect(
        screen.getByRole("listbox", { name: "Tracks" }).getAttribute("aria-multiselectable"),
      ).toBe("true");
      expect(options()).toHaveLength(3);
    });

    it("marks the playing row with aria-current", () => {
      usePlayerStore.setState({ player: { ...IDLE_PLAYER_STATE, current: 2, playing: true } });
      renderList(3);

      expect(options().map((row) => row.getAttribute("aria-current"))).toEqual([
        null,
        "true",
        null,
      ]);
    });

    it("makes exactly one row tabbable, the first at the start", () => {
      renderList(3);

      expect(options().map((row) => row.getAttribute("tabindex"))).toEqual(["0", "-1", "-1"]);
    });

    it("moves focus and the tab stop with the arrow keys and stops at the ends", () => {
      renderList(3);
      options()[0].focus();

      fireEvent.keyDown(options()[0], { key: "ArrowDown" });
      expect(document.activeElement).toBe(options()[1]);
      expect(options().map((row) => row.getAttribute("tabindex"))).toEqual(["-1", "0", "-1"]);

      fireEvent.keyDown(options()[1], { key: "ArrowDown" });
      fireEvent.keyDown(options()[2], { key: "ArrowDown" });
      expect(document.activeElement).toBe(options()[2]);

      fireEvent.keyDown(options()[2], { key: "ArrowUp" });
      expect(document.activeElement).toBe(options()[1]);
    });

    it("leaves Ctrl+Arrow to the volume shortcut", () => {
      renderList(3);
      options()[0].focus();

      fireEvent.keyDown(options()[0], { key: "ArrowDown", ctrlKey: true });

      expect(document.activeElement).toBe(options()[0]);
    });
  });

  describe("selection", () => {
    const selected = () =>
      screen.getAllByRole("option").map((row) => row.getAttribute("aria-selected") === "true");

    it("selects with Ctrl+click and ranges with Shift+click without playing", () => {
      const { onPlay } = renderList(5);
      const rows = () => screen.getAllByRole("option");

      fireEvent.click(rows()[1], { ctrlKey: true });
      fireEvent.click(rows()[3], { ctrlKey: true });
      expect(selected()).toEqual([false, true, false, true, false]);

      fireEvent.click(rows()[4], { shiftKey: true });
      expect(selected()).toEqual([false, false, false, true, true]);
      expect(onPlay).not.toHaveBeenCalled();
    });

    it("a plain click plays and selects only that row", () => {
      const { onPlay } = renderList(3);
      const rows = () => screen.getAllByRole("option");
      fireEvent.click(rows()[0], { ctrlKey: true });
      fireEvent.click(rows()[1], { ctrlKey: true });

      fireEvent.click(rows()[2]);

      expect(selected()).toEqual([false, false, true]);
      expect(onPlay).toHaveBeenCalledTimes(1);
    });
  });

  describe("context menu", () => {
    it("opens on right-click for that row and plays it next", () => {
      renderList(3);

      fireEvent.contextMenu(screen.getAllByRole("option")[1]);
      fireEvent.click(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.playNext }));

      expect(PlayerService.playNext).toHaveBeenCalledWith([2]);
      expect(screen.queryByRole("menu")).toBeNull();
    });

    it("applies Add to queue to every selected row in visible order", () => {
      renderList(5);
      const rows = () => screen.getAllByRole("option");
      fireEvent.click(rows()[3], { ctrlKey: true });
      fireEvent.click(rows()[0], { ctrlKey: true });

      fireEvent.contextMenu(rows()[3]);
      fireEvent.click(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.addToQueue }));

      expect(PlayerService.enqueue).toHaveBeenCalledWith([1, 4]);
    });

    it("right-clicking a row outside the selection selects it alone", () => {
      renderList(5);
      const rows = () => screen.getAllByRole("option");
      fireEvent.click(rows()[0], { ctrlKey: true });

      fireEvent.contextMenu(rows()[2]);
      fireEvent.click(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.playNext }));

      expect(PlayerService.playNext).toHaveBeenCalledWith([3]);
    });

    it("opens from the more button, offers the single-track items and a disabled playlist item", () => {
      renderList(3);

      fireEvent.click(screen.getAllByRole("button", { name: TRACK_ROW_LABELS.more })[0]);

      const playlist = screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.addToPlaylist });
      expect(playlist.getAttribute("aria-disabled")).toBe("true");
      expect(playlist.getAttribute("title")).toBe(TRACK_ROW_LABELS.arrivesWithPlaylists);
      expect(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.properties })).toBeTruthy();
    });

    it("asks the core to show the file, never passing a path", () => {
      renderList(3);

      fireEvent.contextMenu(screen.getAllByRole("option")[2]);
      fireEvent.click(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.showInFolder }));

      expect(LibraryService.showInFolder).toHaveBeenCalledWith(3);
    });

    it("opens Properties as a modal dialog from the menu", () => {
      vi.mocked(TagService.details).mockReturnValue(new Promise(() => undefined));
      renderList(3);

      fireEvent.contextMenu(screen.getAllByRole("option")[0]);
      fireEvent.click(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.properties }));

      expect(screen.getByRole("dialog").getAttribute("aria-modal")).toBe("true");
      expect(TagService.details).toHaveBeenCalledWith(1);
      expect(screen.queryByRole("menu")).toBeNull();
    });

    it("opens the tag editor from Edit title & artist", () => {
      vi.mocked(TagService.details).mockReturnValue(new Promise(() => undefined));
      renderList(3);

      fireEvent.contextMenu(screen.getAllByRole("option")[1]);
      fireEvent.click(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.editTags }));

      expect(screen.getByRole("dialog")).toBeTruthy();
      expect(TagService.details).toHaveBeenCalledWith(2);
    });

    it("closes on Escape and gives focus back to the more button", () => {
      renderList(3);
      const more = screen.getAllByRole("button", { name: TRACK_ROW_LABELS.more })[0];
      more.focus();
      fireEvent.click(more);

      fireEvent.keyDown(screen.getByRole("menu"), { key: "Escape" });

      expect(screen.queryByRole("menu")).toBeNull();
      expect(document.activeElement).toBe(more);
    });

    it("does not move row focus while arrow keys drive the menu", () => {
      renderList(3);
      screen.getAllByRole("option")[0].focus();
      fireEvent.contextMenu(screen.getAllByRole("option")[0]);

      fireEvent.keyDown(screen.getByRole("menu"), { key: "ArrowDown" });

      expect(document.activeElement).toBe(screen.getAllByRole("menuitem")[1]);
    });
  });
});
