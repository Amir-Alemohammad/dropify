import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlayerService", () => ({
  PlayerService: { seek: vi.fn() },
}));

import { IDLE_PLAYER_STATE } from "../../constants/player";
import { PlayerService } from "../../services/PlayerService";
import { useLibraryStore } from "../../state/useLibraryStore";
import { usePlayerStore } from "../../state/usePlayerStore";
import type { Track } from "../../types/generated/Track";
import { SeekBar } from "../SeekBar";

const service = vi.mocked(PlayerService);

const setPosition = (position_ms: number) =>
  act(() => usePlayerStore.setState((s) => ({ player: { ...s.player, position_ms } })));

describe("SeekBar", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    service.seek.mockResolvedValue(IDLE_PLAYER_STATE);
    HTMLElement.prototype.setPointerCapture = vi.fn();
    useLibraryStore.setState({
      tracksById: { 1: { id: 1, duration_ms: 225_000 } as Track },
      order: [1],
    });
    usePlayerStore.setState({
      player: { ...IDLE_PLAYER_STATE, current: 1, playing: true, position_ms: 83_000 },
    });
  });
  afterEach(cleanup);

  const slider = () => {
    const bar = screen.getByRole("slider");
    bar.getBoundingClientRect = () => ({ left: 0, width: 200 }) as DOMRect;
    return bar;
  };

  it("exposes slider values and a readable value text", () => {
    render(<SeekBar />);
    const bar = slider();
    expect(bar.getAttribute("aria-valuemin")).toBe("0");
    expect(bar.getAttribute("aria-valuemax")).toBe("225");
    expect(bar.getAttribute("aria-valuenow")).toBe("83");
    expect(bar.getAttribute("aria-valuetext")).toBe("1:23 of 3:45");
  });

  it("is disabled without a known duration", () => {
    useLibraryStore.setState({ tracksById: { 1: { id: 1, duration_ms: 0 } as Track } });
    render(<SeekBar />);
    const bar = slider();
    expect(bar.getAttribute("aria-disabled")).toBe("true");
    fireEvent.pointerDown(bar, { clientX: 100 });
    fireEvent.pointerUp(bar);
    expect(service.seek).not.toHaveBeenCalled();
  });

  it("seeks once on release and ignores position events during the drag", () => {
    render(<SeekBar />);
    const bar = slider();

    fireEvent.pointerDown(bar, { clientX: 20, pointerId: 1 });
    fireEvent.pointerMove(bar, { clientX: 100, pointerId: 1 });
    setPosition(84_000);
    setPosition(84_250);

    expect(bar.getAttribute("aria-valuetext")).toBe("1:52 of 3:45");
    expect(service.seek).not.toHaveBeenCalled();

    fireEvent.pointerUp(bar, { pointerId: 1 });
    expect(service.seek).toHaveBeenCalledTimes(1);
    expect(service.seek).toHaveBeenCalledWith(112_500);
  });

  it("keeps showing the target after release until the position catches up", () => {
    render(<SeekBar />);
    const bar = slider();
    fireEvent.pointerDown(bar, { clientX: 100 });
    fireEvent.pointerUp(bar);

    setPosition(84_500);
    expect(bar.getAttribute("aria-valuenow")).toBe("112");
    setPosition(112_750);
    expect(bar.getAttribute("aria-valuenow")).toBe("112");
    setPosition(113_000);
    expect(bar.getAttribute("aria-valuenow")).toBe("113");
  });

  it("seeks to the click point", () => {
    render(<SeekBar />);
    const bar = slider();
    fireEvent.pointerDown(bar, { clientX: 50 });
    fireEvent.pointerUp(bar);
    expect(service.seek).toHaveBeenCalledWith(56_250);
  });

  it("seeks by 5 seconds with the arrow keys", () => {
    render(<SeekBar />);
    const bar = slider();
    fireEvent.keyDown(bar, { key: "ArrowRight" });
    expect(service.seek).toHaveBeenLastCalledWith(88_000);
    fireEvent.keyDown(bar, { key: "ArrowLeft" });
    expect(service.seek).toHaveBeenLastCalledWith(83_000);
  });

  it("shows elapsed and total times in the tabular mono style", () => {
    render(<SeekBar />);
    expect(screen.getByText("1:23").className).toContain("num");
    expect(screen.getByText("3:45").className).toContain("num");
  });
});
