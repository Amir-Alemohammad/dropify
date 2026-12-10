import { cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../services/PlayerService", () => ({
  PlayerService: { next: vi.fn(), togglePlay: vi.fn(), setVolume: vi.fn() },
}));
vi.mock("../../services/AppService", () => ({
  AppService: { quit: vi.fn() },
}));

import { IDLE_PLAYER_STATE } from "../../constants/player";
import { AppService } from "../../services/AppService";
import { PlayerService } from "../../services/PlayerService";
import { Selection } from "../../services/library/Selection";
import { useSelectionStore } from "../../state/useSelectionStore";
import { useLibraryStore } from "../../state/useLibraryStore";
import { usePlayerStore } from "../../state/usePlayerStore";
import { useShortcuts } from "../useShortcuts";

const service = vi.mocked(PlayerService);
const appService = vi.mocked(AppService);

function Probe() {
  useShortcuts();
  return <input aria-label="field" />;
}

const press = (init: KeyboardEventInit, target: EventTarget = window) => {
  const event = new KeyboardEvent("keydown", { cancelable: true, bubbles: true, ...init });
  target.dispatchEvent(event);
  return event;
};

describe("useShortcuts", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    service.next.mockResolvedValue(IDLE_PLAYER_STATE);
    service.togglePlay.mockResolvedValue(IDLE_PLAYER_STATE);
    usePlayerStore.setState({
      player: { ...IDLE_PLAYER_STATE, current: 1 },
      pendingVolume: null,
    });
    useLibraryStore.setState({ order: [1] });
  });
  afterEach(cleanup);

  it("adds one window listener and removes it on unmount", () => {
    const add = vi.spyOn(window, "addEventListener");
    const remove = vi.spyOn(window, "removeEventListener");
    const view = render(<Probe />);
    view.rerender(<Probe />);
    expect(add.mock.calls.filter(([name]) => name === "keydown")).toHaveLength(1);
    view.unmount();
    expect(remove.mock.calls.filter(([name]) => name === "keydown")).toHaveLength(1);
    add.mockRestore();
    remove.mockRestore();
  });

  it("prevents the default only for a handled key", () => {
    render(<Probe />);
    expect(press({ key: "ArrowRight", ctrlKey: true }).defaultPrevented).toBe(true);
    expect(service.next).toHaveBeenCalledTimes(1);
    expect(press({ key: "ArrowRight" }).defaultPrevented).toBe(false);
    expect(service.next).toHaveBeenCalledTimes(1);
  });

  it("ignores keys typed into a text field", () => {
    const view = render(<Probe />);
    const field = view.getByLabelText("field");
    expect(press({ key: " " }, field).defaultPrevented).toBe(false);
    expect(service.togglePlay).not.toHaveBeenCalled();
  });

  it("Escape clears the selection", () => {
    useSelectionStore.setState({
      selection: Selection.empty().apply([1], 1, { toggle: false, range: false }),
    });
    render(<Probe />);

    press({ key: "Escape" });

    expect(useSelectionStore.getState().selection.size).toBe(0);
  });

  it("Ctrl+F focuses the search box", () => {
    const view = render(
      <>
        <Probe />
        <input type="search" aria-label="search" />
      </>,
    );

    press({ key: "f", code: "KeyF", ctrlKey: true });

    expect(document.activeElement).toBe(view.getByLabelText("search"));
  });

  it("stays out of the way while a modal dialog is open", () => {
    render(
      <>
        <Probe />
        <div className="dialog" role="dialog" aria-modal="true" />
      </>,
    );

    expect(press({ key: "ArrowRight", ctrlKey: true }).defaultPrevented).toBe(false);
    expect(service.next).not.toHaveBeenCalled();
  });

  it("Ctrl+F focuses search on the Persian layout too", () => {
    const view = render(
      <>
        <Probe />
        <input type="search" aria-label="search" />
      </>,
    );

    press({ key: "ب", code: "KeyF", ctrlKey: true });

    expect(document.activeElement).toBe(view.getByLabelText("search"));
  });

  it("keeps the player shortcuts while the overlay queue drawer is open", () => {
    render(
      <>
        <Probe />
        <aside className="queue" role="dialog" aria-modal="true" />
      </>,
    );

    expect(press({ key: "ArrowRight", ctrlKey: true }).defaultPrevented).toBe(true);
    expect(service.next).toHaveBeenCalledTimes(1);
  });

  it("does not swallow Enter or Escape when they have nothing to act on", () => {
    render(<Probe />);

    expect(press({ key: "Enter" }).defaultPrevented).toBe(false);
    expect(press({ key: "Escape" }).defaultPrevented).toBe(false);
  });

  it("Ctrl+Q asks the core to quit", () => {
    appService.quit.mockResolvedValue(undefined);
    render(<Probe />);

    expect(press({ key: "q", code: "KeyQ", ctrlKey: true }).defaultPrevented).toBe(true);

    expect(appService.quit).toHaveBeenCalledTimes(1);
  });
});
