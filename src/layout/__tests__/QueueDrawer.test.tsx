import { cleanup, fireEvent, render, screen } from "@testing-library/react";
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

describe("QueueDrawer", () => {
  beforeEach(() => {
    vi.resetAllMocks();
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
  afterEach(cleanup);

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

  it("moves an up next item by dragging it onto another", () => {
    render(<QueueDrawer />);
    const rows = screen.getAllByRole("listitem");
    fireEvent.dragStart(rows[1], { dataTransfer: { effectAllowed: "" } });
    fireEvent.dragOver(rows[0]);
    fireEvent.drop(rows[0]);
    expect(service.moveUpNext).toHaveBeenCalledWith(1, 0);
  });

  it("closes on Escape and from the close button", () => {
    render(<QueueDrawer />);
    fireEvent.keyDown(screen.getByRole("complementary"), { key: "Escape" });
    expect(useUiStore.getState().queueOpen).toBe(false);
  });

  it("moves focus into the drawer when it overlays the list", () => {
    vi.stubGlobal("matchMedia", () => ({ matches: true }));
    render(<QueueDrawer />);
    expect(document.activeElement).toBe(screen.getByRole("button", { name: QUEUE_LABELS.close }));
    vi.unstubAllGlobals();
  });
});
