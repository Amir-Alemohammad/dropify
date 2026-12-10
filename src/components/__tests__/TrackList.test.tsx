import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlayerService", () => ({
  PlayerService: { playNext: vi.fn(), enqueue: vi.fn() },
}));
vi.mock("../../services/TagService", () => ({ TagService: { details: vi.fn() } }));
vi.mock("../../services/LibraryService", () => ({ LibraryService: { showInFolder: vi.fn() } }));

import { SCROLL_SETTLE_MS } from "../../constants/uiPrefs";
import { VIRTUALIZE_ABOVE } from "../../constants/views";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import { IDLE_PLAYER_STATE } from "../../constants/player";
import { CONTEXT_MENU_LABELS, PLAYLIST_LABELS, TRACK_ROW_LABELS } from "../../constants/labels";
import { LibraryService } from "../../services/LibraryService";
import { RowShortcuts } from "../../services/library/RowShortcuts";
import { useLibraryStore } from "../../state/useLibraryStore";
import { useUiStore } from "../../state/useUiStore";
import { Selection } from "../../services/library/Selection";
import { TagService } from "../../services/TagService";
import { PlayerService } from "../../services/PlayerService";
import { usePlayerStore } from "../../state/usePlayerStore";
import { useTrackDialogStore } from "../../state/useTrackDialogStore";
import { useSelectionStore } from "../../state/useSelectionStore";
import { TrackDialogHost } from "../TrackDialogHost";
import { TrackList } from "../TrackList";

/** Gives every element a size; removed again by `restoreListSize`. */
function stubListSize(width: number, height: number) {
  Object.defineProperty(HTMLElement.prototype, "clientWidth", { configurable: true, value: width });
  Object.defineProperty(HTMLElement.prototype, "clientHeight", {
    configurable: true,
    value: height,
  });
}

function restoreListSize() {
  Reflect.deleteProperty(HTMLElement.prototype, "clientWidth");
  Reflect.deleteProperty(HTMLElement.prototype, "clientHeight");
}

const LOADED_FOLDER = { path: "/music" } as never;

const tracksOf = (count: number) => Array.from({ length: count }, (_, i) => makeTrack(i + 1));

function renderList(count: number) {
  const onPlay = vi.fn();
  render(
    <>
      <TrackList tracks={tracksOf(count)} onPlay={onPlay} onOpenArtist={vi.fn()} />
      <TrackDialogHost />
    </>,
  );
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
    useTrackDialogStore.setState({ dialog: null });
  });
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    Reflect.deleteProperty(HTMLElement.prototype, "scrollHeight");
    restoreListSize();
  });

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

    it("has exactly one tab stop in the whole list, buttons included", () => {
      renderList(4);

      const stops = document
        .querySelector(".rows")
        ?.querySelectorAll('[tabindex="0"], button:not([tabindex="-1"]):not(:disabled)');
      expect(stops).toHaveLength(1);
      expect(stops?.[0]).toBe(options()[0]);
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

    it("opens from the more button, offers the single-track items and an enabled playlist item", () => {
      renderList(3);

      fireEvent.click(screen.getAllByRole("button", { name: TRACK_ROW_LABELS.more })[0]);

      const playlist = screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.addToPlaylist });
      expect(playlist.getAttribute("aria-disabled")).toBeNull();
      expect(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.properties })).toBeTruthy();
      expect(
        screen.queryByRole("menuitem", { name: CONTEXT_MENU_LABELS.removeFromPlaylist }),
      ).toBeNull();
    });

    it("swaps the menu for the playlist picker when Add to playlist is chosen", () => {
      renderList(3);
      fireEvent.click(screen.getAllByRole("button", { name: TRACK_ROW_LABELS.more })[0]);

      fireEvent.click(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.addToPlaylist }));

      expect(screen.getByRole("menu", { name: PLAYLIST_LABELS.pickerMenu })).toBeTruthy();
      expect(screen.getByRole("menuitem", { name: PLAYLIST_LABELS.newPlaylistItem })).toBeTruthy();
      expect(screen.queryByRole("menu", { name: CONTEXT_MENU_LABELS.menu })).toBeNull();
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

  describe("menu extras and virtualised focus", () => {
    it("Go to artist opens that artist's view", () => {
      useUiStore.setState({ view: "all", artist: null });
      renderList(3);

      fireEvent.contextMenu(screen.getAllByRole("option")[1]);
      fireEvent.click(screen.getByRole("menuitem", { name: CONTEXT_MENU_LABELS.goToArtist }));

      expect(useUiStore.getState().artist).toBe("Artist 2");
    });

    it("marks the more button of the open menu as expanded", () => {
      renderList(3);
      const more = () => screen.getAllByRole("button", { name: TRACK_ROW_LABELS.more });

      fireEvent.click(more()[1]);

      expect(more().map((button) => button.getAttribute("aria-expanded"))).toEqual([
        "false",
        "true",
        "false",
      ]);
    });

    it("keeps the focused row drawn when it is scrolled out of view, so Enter still plays it", () => {
      // happy-dom has no layout; give the list a window so the virtualizer can compute a range.
      stubListSize(800, 600);
      const { onPlay } = renderList(VIRTUALIZE_ABOVE + 500);
      const rows = () => Array.from(document.querySelectorAll<HTMLElement>(".row.track"));
      rows()[0].focus();
      fireEvent.keyDown(rows()[0], { key: "ArrowDown" });
      const focused = document.activeElement as HTMLElement;
      expect(focused.getAttribute("data-track-id")).toBe("2");

      const wrap = document.querySelector(".list-wrap") as HTMLElement;
      wrap.scrollTop = 40_000;
      fireEvent.scroll(wrap);

      const ids = rows().map((row) => row.getAttribute("data-track-id"));
      expect(ids).toContain("2");
      expect(ids).not.toContain("1");
      expect(document.activeElement).toBe(focused);
      expect(rows().filter((row) => row.getAttribute("tabindex") === "0")).toEqual([focused]);

      new RowShortcuts().playFocusedRow();
      expect(onPlay).toHaveBeenCalledWith(expect.objectContaining({ id: 2 }));
    });
  });
  describe("reveal request from the player bar", () => {
    const wrap = () => document.querySelector(".list-wrap") as HTMLElement;

    it("centres the requested row once and clears the request", () => {
      stubListSize(800, 600);
      useUiStore.setState({ revealId: 60 });

      renderList(100);

      // Row 60 (index 59) starts at 59 * 52 px; half the spare viewport height goes above it.
      expect(wrap().scrollTop).toBe(59 * 52 - (600 - 52) / 2);
      expect(useUiStore.getState().revealId).toBeNull();
    });

    it("does the same for a virtual list", async () => {
      stubListSize(800, 600);
      // happy-dom has no layout: give the scroll area its full height so the target is not clamped to 0.
      Object.defineProperty(HTMLElement.prototype, "scrollHeight", {
        configurable: true,
        value: (VIRTUALIZE_ABOVE + 500) * 52,
      });
      // The virtualizer measures its scroll area with getBoundingClientRect.
      vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({
        top: 0,
        height: 600,
        width: 800,
      } as DOMRect);
      useUiStore.setState({ revealId: 1500 });

      renderList(VIRTUALIZE_ABOVE + 500);

      await waitFor(() => expect(wrap().scrollTop).toBe(1499 * 52 - (600 - 52) / 2));
    });

    it("drops a request for a track the list does not have", () => {
      useUiStore.setState({ revealId: 999 });

      renderList(10);

      expect(wrap().scrollTop).toBe(0);
      expect(useUiStore.getState().revealId).toBeNull();
    });
  });
  describe("scroll memory", () => {
    const wrap = () => document.querySelector(".list-wrap") as HTMLElement;

    beforeEach(() => {
      vi.useFakeTimers();
      useUiStore.setState({ view: "all", artist: null, scrolls: {}, prefsLoaded: true });
      useLibraryStore.setState({ folder: LOADED_FOLDER });
    });
    afterEach(() => vi.useRealTimers());

    it("puts a plain list back where the view was left", () => {
      useUiStore.setState({ scrolls: { all: 420 } });

      renderList(50);

      expect(wrap().scrollTop).toBe(420);
    });

    it("puts a virtual list back where the view was left", () => {
      stubListSize(800, 600);
      useUiStore.setState({ scrolls: { all: 40_000 } });

      renderList(VIRTUALIZE_ABOVE + 500);

      expect(wrap().scrollTop).toBe(40_000);
    });

    it("remembers the scroll position once the list stands still", () => {
      renderList(50);

      wrap().scrollTop = 300;
      fireEvent.scroll(wrap());
      expect(useUiStore.getState().scrolls.all).toBeUndefined();
      vi.advanceTimersByTime(SCROLL_SETTLE_MS);

      expect(useUiStore.getState().scrolls.all).toBe(300);
    });

    it("keeps each view's own position", () => {
      useUiStore.setState({ view: "recent", scrolls: { all: 100, recent: 250 } });

      renderList(50);

      expect(wrap().scrollTop).toBe(250);
    });

    it("does not remember positions in the Artist view", () => {
      useUiStore.setState({ view: "artist", artist: "A" });
      renderList(50);

      wrap().scrollTop = 300;
      fireEvent.scroll(wrap());
      vi.advanceTimersByTime(SCROLL_SETTLE_MS);

      expect(useUiStore.getState().scrolls).toEqual({});
    });

    it("saves a pending position when the list goes away", () => {
      const { unmount } = render(
        <TrackList tracks={tracksOf(50)} onPlay={vi.fn()} onOpenArtist={vi.fn()} />,
      );

      wrap().scrollTop = 180;
      fireEvent.scroll(wrap());
      unmount();

      expect(useUiStore.getState().scrolls.all).toBe(180);
    });

    describe("waiting for the saved preferences and the library", () => {
      it("restores when the preferences arrive after the list is drawn (saved view all)", () => {
        useUiStore.setState({ prefsLoaded: false });
        renderList(50);
        expect(wrap().scrollTop).toBe(0);

        act(() => useUiStore.setState({ scrolls: { all: 420 }, prefsLoaded: true }));

        expect(wrap().scrollTop).toBe(420);
      });

      it("restores when the library arrives after the preferences", () => {
        useUiStore.setState({ scrolls: { all: 420 } });
        useLibraryStore.setState({ folder: null });
        renderList(50);
        expect(wrap().scrollTop).toBe(0);

        act(() => useLibraryStore.setState({ folder: LOADED_FOLDER }));

        expect(wrap().scrollTop).toBe(420);
      });

      it("restores only once: a later library change does not scroll again", () => {
        useUiStore.setState({ scrolls: { all: 420 } });
        renderList(50);
        wrap().scrollTop = 90;
        fireEvent.scroll(wrap());

        act(() => useLibraryStore.setState({ folder: { path: "/music" } as never }));

        expect(wrap().scrollTop).toBe(90);
      });

      it("does not override a scroll the user made before the restore", () => {
        useUiStore.setState({ prefsLoaded: false });
        renderList(50);
        wrap().scrollTop = 60;
        fireEvent.scroll(wrap());

        act(() => useUiStore.setState({ scrolls: { all: 420 }, prefsLoaded: true }));

        expect(wrap().scrollTop).toBe(60);
      });

      it("does not remember the position a search clamps the list to", () => {
        renderList(50);
        useUiStore.setState({ query: "zzz" });
        wrap().scrollTop = 5;
        fireEvent.scroll(wrap());
        vi.advanceTimersByTime(SCROLL_SETTLE_MS);
        useUiStore.setState({ query: "" });

        expect(useUiStore.getState().scrolls.all).toBeUndefined();
      });
    });
  });
});
