import { beforeEach, describe, expect, it, vi } from "vitest";
import { ShortcutController } from "../ShortcutController";

const player = {
  togglePlay: vi.fn(),
  next: vi.fn(),
  previous: vi.fn(),
  volume: vi.fn(),
  setVolume: vi.fn(),
};

const press = (key: string, init: KeyboardEventInit = {}, target?: HTMLElement) => {
  const event = new KeyboardEvent("keydown", { key, ...init });
  if (target) {
    Object.defineProperty(event, "target", { value: target });
  }
  return event;
};

describe("ShortcutController", () => {
  let controller: ShortcutController;

  beforeEach(() => {
    vi.resetAllMocks();
    player.volume.mockReturnValue(50);
    controller = new ShortcutController(player);
  });

  it("Ctrl+Right is next and Ctrl+Left is previous", () => {
    expect(controller.handle(press("ArrowRight", { ctrlKey: true }), false)).toBe(true);
    expect(player.next).toHaveBeenCalledTimes(1);
    controller.handle(press("ArrowLeft", { ctrlKey: true }), false);
    expect(player.previous).toHaveBeenCalledTimes(1);
  });

  it("Ctrl+Up and Ctrl+Down move the volume by 5", () => {
    controller.handle(press("ArrowUp", { ctrlKey: true }), false);
    expect(player.setVolume).toHaveBeenLastCalledWith(55);
    controller.handle(press("ArrowDown", { ctrlKey: true }), false);
    expect(player.setVolume).toHaveBeenLastCalledWith(45);
  });

  it("clamps the volume to 0-100", () => {
    player.volume.mockReturnValue(98);
    controller.handle(press("ArrowUp", { ctrlKey: true }), false);
    expect(player.setVolume).toHaveBeenLastCalledWith(100);
    player.volume.mockReturnValue(3);
    controller.handle(press("ArrowDown", { ctrlKey: true }), false);
    expect(player.setVolume).toHaveBeenLastCalledWith(0);
  });

  it("Space toggles play", () => {
    expect(controller.handle(press(" "), false)).toBe(true);
    expect(player.togglePlay).toHaveBeenCalledTimes(1);
  });

  it("does nothing while focus is in a text field", () => {
    expect(controller.handle(press(" "), true)).toBe(false);
    expect(controller.handle(press("ArrowRight", { ctrlKey: true }), true)).toBe(false);
    expect(player.togglePlay).not.toHaveBeenCalled();
    expect(player.next).not.toHaveBeenCalled();
  });

  it("lets a focused button keep Space", () => {
    const button = document.createElement("button");
    expect(controller.handle(press(" ", {}, button), false)).toBe(false);
    expect(player.togglePlay).not.toHaveBeenCalled();
  });

  it("ignores plain arrows and other modifier combinations", () => {
    expect(controller.handle(press("ArrowRight"), false)).toBe(false);
    expect(controller.handle(press("ArrowRight", { ctrlKey: true, shiftKey: true }), false)).toBe(
      false,
    );
    expect(player.next).not.toHaveBeenCalled();
  });
});
