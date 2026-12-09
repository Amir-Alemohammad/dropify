import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlayerService", () => ({
  PlayerService: {
    jumpTo: vi.fn(),
    removeUpNext: vi.fn(),
    moveUpNext: vi.fn(),
    clearUpNext: vi.fn(),
  },
}));

import { QUEUE_LABELS } from "../../constants/labels";
import { IDLE_PLAYER_STATE } from "../../constants/player";
import { PlayerService } from "../../services/PlayerService";
import { useLibraryStore } from "../../state/useLibraryStore";
import { usePlayerStore } from "../../state/usePlayerStore";
import { useUiStore } from "../../state/useUiStore";
import type { QueueSnapshot } from "../../types/generated/QueueSnapshot";
import type { Track } from "../../types/generated/Track";
import { QueueDrawer } from "../QueueDrawer";

const service = vi.mocked(PlayerService);
const track = (id: number, title: string) =>
  ({ id, title, artist: "Ann", file_name: `${id}.mp3`, cover_path: null }) as Track;

const snapshot = (patch: Partial<QueueSnapshot> = {}): QueueSnapshot => ({
  current: 1,
  up_next: [2, 3],
  then: [4, 5],
  then_total: 2,
  ...patch,
});

function setQueue(queue: QueueSnapshot, shuffle = false) {
  usePlayerStore.setState({
    queue,
    player: { ...IDLE_PLAYER_STATE, current: queue.current, shuffle, context_label: "All tracks" },
  });
}

/** Makes the window count as narrow (overlay) or wide for the drawer. */
const stubOverlay = (narrow: boolean) =>
  vi.stubGlobal("matchMedia", () => ({
    matches: narrow,
    addEventListener: () => {},
    removeEventListener: () => {},
  }));

/** Gives each row a 40 px box stacked from the top, since happy-dom has no layout. */
function stubRowRects() {
  document.querySelectorAll<HTMLElement>("[data-row-index]").forEach((row) => {
    const top = Number(row.dataset.rowIndex) * 40;
    row.getBoundingClientRect = () => ({ top, bottom: top + 40, height: 40 }) as DOMRect;
  });
}

const grip = (index: number) =>
  document.querySelector(`[data-row-index="${index}"] .queue-row__grip`) as HTMLElement;

describe("QueueDrawer", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    stubOverlay(false);
    service.jumpTo.mockResolvedValue(snapshot());
    service.removeUpNext.mockResolvedValue(snapshot());
    service.moveUpNext.mockResolvedValue(snapshot());
    service.clearUpNext.mockResolvedValue(snapshot({ up_next: [] }));
    useLibraryStore.setState({
      tracksById: {
        1: track(1, "Alpha"),
        2: track(2, "Beta"),
        3: track(3, "Gamma"),
        4: track(4, "Delta"),
        5: track(5, "Epsilon"),
      },
    });
    useUiStore.setState({ queueOpen: true, toast: null });
    setQueue(snapshot());
  });
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it("renders nothing while closed", () => {
    useUiStore.setState({ queueOpen: false });
    render(<QueueDrawer />);
    expect(screen.queryByRole("complementary")).toBeNull();
  });

  it("renders the three sections from the snapshot", () => {
    render(<QueueDrawer />);
    expect(screen.getByRole("heading", { name: "Now playing" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Next up · added by you" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Then, from All tracks" })).toBeTruthy();
    for (const title of ["Alpha", "Beta", "Gamma", "Delta", "Epsilon"]) {
      expect(screen.getByText(title)).toBeTruthy();
    }
  });

  it("marks the rest of the context as shuffled when shuffle is on", () => {
    setQueue(snapshot(), true);
    render(<QueueDrawer />);
    expect(screen.getByRole("heading", { name: "Then, from All tracks (shuffled)" })).toBeTruthy();
  });

  it("shows 50 upcoming tracks and 'and 1950 more' for a 2,000-track context", () => {
    const then = Array.from({ length: 2000 }, (_, i) => 100 + i);
    setQueue(snapshot({ up_next: [], then, then_total: 2000 }));
    render(<QueueDrawer />);
    expect(screen.getAllByRole("listitem")).toHaveLength(50);
    expect(screen.getByText("and 1950 more")).toBeTruthy();
  });

  it("shows a fallback for tracks that are not in the library", () => {
    setQueue(snapshot({ current: 99, up_next: [98], then: [], then_total: 0 }));
    render(<QueueDrawer />);
    expect(screen.getAllByText(QUEUE_LABELS.unknownTrack)).toHaveLength(2);
  });

  it("removes an up next item by its position", () => {
    render(<QueueDrawer />);
    fireEvent.click(screen.getAllByRole("button", { name: QUEUE_LABELS.remove })[1]);
    expect(service.removeUpNext).toHaveBeenCalledWith(1);
  });

  it("clears up next", () => {
    render(<QueueDrawer />);
    fireEvent.click(screen.getByRole("button", { name: QUEUE_LABELS.clear }));
    expect(service.clearUpNext).toHaveBeenCalledTimes(1);
  });

  it("jumps to a Then item by its index after the up next items", () => {
    render(<QueueDrawer />);
    fireEvent.click(screen.getByRole("button", { name: /Epsilon/ }));
    expect(service.jumpTo).toHaveBeenCalledWith(3);
  });

  it("keeps Then rows mounted when the track advances and every position shifts", () => {
    setQueue(snapshot({ up_next: [], then: [4, 5], then_total: 2 }));
    render(<QueueDrawer />);
    const epsilon = screen.getByRole("button", { name: /Epsilon/ });

    act(() => setQueue(snapshot({ current: 4, up_next: [], then: [5], then_total: 1 })));

    expect(screen.getByRole("button", { name: /Epsilon/ })).toBe(epsilon);
  });

  it("jumps to an up next item by its own position", () => {
    render(<QueueDrawer />);
    fireEvent.click(screen.getByRole("button", { name: /Gamma/ }));
    expect(service.jumpTo).toHaveBeenCalledWith(1);
  });

  it("moves an up next item with Alt+ArrowUp and announces it", () => {
    render(<QueueDrawer />);
    const row = screen.getByRole("button", { name: /Gamma/ });
    fireEvent.keyDown(row, { key: "ArrowUp", altKey: true });
    expect(service.moveUpNext).toHaveBeenCalledWith(1, 0);
    expect(screen.getByRole("status").textContent).toBe(QUEUE_LABELS.moved(1, 0, 2));
  });

  it("moves an up next item by dragging its grip and shows the drop edge", () => {
    render(<QueueDrawer />);
    stubRowRects();
    fireEvent.pointerDown(grip(1), { button: 0, pointerId: 1, clientY: 60 });
    fireEvent.pointerMove(grip(1), { pointerId: 1, clientY: 10 });
    expect(document.querySelector('[data-row-index="0"]')?.getAttribute("data-drop-edge")).toBe(
      "before",
    );
    fireEvent.pointerUp(grip(1), { pointerId: 1 });
    expect(service.moveUpNext).toHaveBeenCalledWith(1, 0);
  });

  it("aborts a drag on pointercancel, lost capture and Escape", () => {
    render(<QueueDrawer />);
    stubRowRects();
    for (const abort of [
      () => fireEvent.pointerCancel(grip(1)),
      () => fireEvent.lostPointerCapture(grip(1)),
      () => fireEvent.keyDown(document, { key: "Escape" }),
    ]) {
      fireEvent.pointerDown(grip(1), { button: 0, pointerId: 1, clientY: 60 });
      fireEvent.pointerMove(grip(1), { pointerId: 1, clientY: 10 });
      abort();
      fireEvent.pointerUp(grip(1), { pointerId: 1 });
    }
    expect(service.moveUpNext).not.toHaveBeenCalled();
  });

  it("keeps rows keyed apart when the same track is queued twice", () => {
    setQueue(snapshot({ up_next: [2, 2], then: [], then_total: 0 }));
    render(<QueueDrawer />);
    expect(screen.getAllByRole("button", { name: /Beta/ })).toHaveLength(2);
    const keys = Array.from(document.querySelectorAll("[data-row-key]")).map((row) =>
      row.getAttribute("data-row-key"),
    );
    expect(keys).toEqual(["2#0", "2#1"]);
  });

  it("keeps keyboard focus on the moved track so a second press moves it again", async () => {
    service.moveUpNext.mockResolvedValue(snapshot({ up_next: [3, 2] }));
    render(<QueueDrawer />);
    const gamma = screen.getByRole("button", { name: /Gamma/ });
    gamma.focus();
    await act(async () => {
      fireEvent.keyDown(gamma, { key: "ArrowUp", altKey: true });
    });
    expect(service.moveUpNext).toHaveBeenLastCalledWith(1, 0);
    expect(document.activeElement).toBe(screen.getByRole("button", { name: /Gamma/ }));
    expect(document.querySelector('[data-row-index="0"]')?.contains(document.activeElement)).toBe(
      true,
    );
  });

  it("with a duplicate track, focus follows the moved row so a second press moves the same entry", async () => {
    setQueue(snapshot({ up_next: [2, 3, 2], then: [], then_total: 0 }));
    service.moveUpNext
      .mockResolvedValueOnce(snapshot({ up_next: [2, 2, 3], then: [], then_total: 0 }))
      .mockResolvedValueOnce(snapshot({ up_next: [2, 2, 3], then: [], then_total: 0 }));
    render(<QueueDrawer />);
    const second = document.querySelector('[data-row-index="2"] .queue-row__main') as HTMLElement;
    second.focus();
    await act(async () => {
      fireEvent.keyDown(second, { key: "ArrowUp", altKey: true });
    });
    expect(service.moveUpNext).toHaveBeenLastCalledWith(2, 1);
    const focused = document.activeElement as HTMLElement;
    expect(focused.closest("[data-row-index]")?.getAttribute("data-row-index")).toBe("1");
    await act(async () => {
      fireEvent.keyDown(focused, { key: "ArrowUp", altKey: true });
    });
    expect(service.moveUpNext).toHaveBeenLastCalledWith(1, 0);
  });

  it("does not steal focus later when a move failed", async () => {
    service.moveUpNext.mockRejectedValue(new Error("no"));
    render(<QueueDrawer />);
    const gamma = screen.getByRole("button", { name: /Gamma/ });
    gamma.focus();
    await act(async () => {
      fireEvent.keyDown(gamma, { key: "ArrowUp", altKey: true });
    });
    const close = screen.getByRole("button", { name: QUEUE_LABELS.close });
    close.focus();
    act(() => setQueue(snapshot({ up_next: [3, 2] })));
    expect(document.activeElement).toBe(close);
  });

  it("keeps the overlay open when Escape aborts a drag", () => {
    stubOverlay(true);
    render(<QueueDrawer />);
    stubRowRects();
    fireEvent.pointerDown(grip(1), { button: 0, pointerId: 1, clientY: 60 });
    fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
    expect(useUiStore.getState().queueOpen).toBe(true);
    fireEvent.keyDown(document.body, { key: "Escape" });
    expect(useUiStore.getState().queueOpen).toBe(false);
  });

  it("ignores another move while the last one is pending", async () => {
    let finish: (value: QueueSnapshot) => void = () => {};
    service.moveUpNext.mockReturnValue(new Promise((resolve) => (finish = resolve)));
    render(<QueueDrawer />);
    const row = screen.getByRole("button", { name: /Gamma/ });
    fireEvent.keyDown(row, { key: "ArrowUp", altKey: true });
    fireEvent.keyDown(row, { key: "ArrowUp", altKey: true });
    expect(service.moveUpNext).toHaveBeenCalledTimes(1);
    await act(async () => finish(snapshot()));
  });

  it("shows all three sections with an empty line each when nothing is queued", () => {
    setQueue(snapshot({ current: null, up_next: [], then: [], then_total: 0 }));
    render(<QueueDrawer />);
    expect(screen.getByRole("heading", { name: QUEUE_LABELS.nowPlaying })).toBeTruthy();
    expect(screen.getByRole("heading", { name: QUEUE_LABELS.nextUp })).toBeTruthy();
    expect(screen.getByText(QUEUE_LABELS.nextUpEmpty)).toBeTruthy();
    expect(screen.getByText(QUEUE_LABELS.thenEmpty)).toBeTruthy();
    expect(screen.queryByRole("button", { name: QUEUE_LABELS.clear })).toBeNull();
  });

  it("closes on Escape from inside the drawer beside the list", () => {
    render(<QueueDrawer />);
    fireEvent.keyDown(screen.getByRole("complementary"), { key: "Escape" });
    expect(useUiStore.getState().queueOpen).toBe(false);
  });

  describe("as an overlay (1100 px and narrower)", () => {
    const mountOverlay = () => {
      stubOverlay(true);
      return render(
        <>
          <nav className="side">
            <button>Side</button>
          </nav>
          <main className="main" />
          <button>Show queue</button>
          <QueueDrawer />
        </>,
      );
    };

    it("closes on Escape even when focus is outside the drawer", () => {
      mountOverlay();
      (screen.getByRole("button", { name: "Show queue" }) as HTMLElement).focus();
      fireEvent.keyDown(document.body, { key: "Escape" });
      expect(useUiStore.getState().queueOpen).toBe(false);
    });

    it("announces itself as a labelled modal dialog", () => {
      mountOverlay();
      const dialog = screen.getByRole("dialog", { name: QUEUE_LABELS.drawer });
      expect(dialog.getAttribute("aria-modal")).toBe("true");
    });

    it("moves focus in, wraps Tab inside, and makes the page behind inert", () => {
      mountOverlay();
      const close = screen.getByRole("button", { name: QUEUE_LABELS.close });
      expect(document.activeElement).toBe(close);
      expect(document.querySelector(".side")?.hasAttribute("inert")).toBe(true);
      expect(document.querySelector(".main")?.hasAttribute("inert")).toBe(true);

      const buttons = screen.getByRole("dialog").querySelectorAll("button");
      const last = buttons[buttons.length - 1] as HTMLElement;
      last.focus();
      fireEvent.keyDown(last, { key: "Tab" });
      expect(document.activeElement).toBe(close);
    });

    it("returns focus to the opener and lifts the inert background on close", () => {
      stubOverlay(true);
      useUiStore.setState({ queueOpen: false });
      render(
        <>
          <nav className="side" />
          <button>Show queue</button>
          <QueueDrawer />
        </>,
      );
      const opener = screen.getByRole("button", { name: "Show queue" });
      opener.focus();
      act(() => useUiStore.setState({ queueOpen: true }));
      expect(document.activeElement).not.toBe(opener);
      act(() => useUiStore.setState({ queueOpen: false }));
      expect(document.activeElement).toBe(opener);
      expect(document.querySelector(".side")?.hasAttribute("inert")).toBe(false);
    });
  });
});
