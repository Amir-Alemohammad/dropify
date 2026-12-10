import { beforeEach, describe, expect, it, vi } from "vitest";
import { ShortcutController } from "../ShortcutController";

const player = {
  togglePlay: vi.fn(),
  next: vi.fn(),
  previous: vi.fn(),
  volume: vi.fn(),
  setVolume: vi.fn(),
};

const library = {
  focusSearch: vi.fn(),
  playFocusedRow: vi.fn(),
  openRowMenu: vi.fn(),
  dismiss: vi.fn(),
};

const navigation = { openSettings: vi.fn() };

const app = { quit: vi.fn() };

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
    library.focusSearch.mockReturnValue(true);
    library.playFocusedRow.mockReturnValue(true);
    library.openRowMenu.mockReturnValue(true);
    library.dismiss.mockReturnValue(true);
    controller = new ShortcutController(player, library, navigation, app);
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

  it("lets Space toggle play on a slider and a range input", () => {
    const range = document.createElement("input");
    range.type = "range";
    const slider = document.createElement("div");
    slider.setAttribute("role", "slider");
    expect(controller.handle(press(" ", {}, range), false)).toBe(true);
    expect(controller.handle(press(" ", {}, slider), false)).toBe(true);
    expect(player.togglePlay).toHaveBeenCalledTimes(2);
  });

  it.each(["a", "select", "textarea"])("lets a focused %s keep Space", (tag) => {
    const element = document.createElement(tag);
    if (tag === "a") {
      element.setAttribute("href", "#x");
    }
    expect(controller.handle(press(" ", {}, element), false)).toBe(false);
  });

  it("lets a checkbox keep Space", () => {
    const box = document.createElement("input");
    box.type = "checkbox";
    expect(controller.handle(press(" ", {}, box), false)).toBe(false);
  });

  it("ignores held Space, next and previous but repeats volume", () => {
    expect(controller.handle(press(" ", { repeat: true }), false)).toBe(false);
    expect(controller.handle(press("ArrowRight", { ctrlKey: true, repeat: true }), false)).toBe(
      false,
    );
    expect(controller.handle(press("ArrowLeft", { ctrlKey: true, repeat: true }), false)).toBe(
      false,
    );
    expect(controller.handle(press("ArrowUp", { ctrlKey: true, repeat: true }), false)).toBe(true);
    expect(player.togglePlay).not.toHaveBeenCalled();
    expect(player.setVolume).toHaveBeenCalledTimes(1);
  });

  it("ignores plain arrows and other modifier combinations", () => {
    expect(controller.handle(press("ArrowRight"), false)).toBe(false);
    expect(controller.handle(press("ArrowRight", { ctrlKey: true, shiftKey: true }), false)).toBe(
      false,
    );
    expect(player.next).not.toHaveBeenCalled();
  });

  describe("library shortcuts (FR-006-15)", () => {
    it("Ctrl+F focuses search", () => {
      expect(controller.handle(press("f", { ctrlKey: true, code: "KeyF" }), false)).toBe(true);
      expect(library.focusSearch).toHaveBeenCalledTimes(1);
    });

    it("Enter plays the focused row", () => {
      expect(controller.handle(press("Enter"), false)).toBe(true);
      expect(library.playFocusedRow).toHaveBeenCalledTimes(1);
    });

    it("Ctrl+F works on any layout and with Caps Lock, by physical key", () => {
      expect(controller.handle(press("ب", { ctrlKey: true, code: "KeyF" }), false)).toBe(true);
      expect(controller.handle(press("F", { ctrlKey: true, code: "KeyF" }), false)).toBe(true);
      expect(library.focusSearch).toHaveBeenCalledTimes(2);
    });

    it("Ctrl+another letter key is not search", () => {
      expect(controller.handle(press("f", { ctrlKey: true, code: "KeyG" }), false)).toBe(false);
    });

    it("reports Enter, Shift+F10 and Esc as unhandled when they did nothing", () => {
      library.playFocusedRow.mockReturnValue(false);
      library.openRowMenu.mockReturnValue(false);
      library.dismiss.mockReturnValue(false);

      expect(controller.handle(press("Enter"), false)).toBe(false);
      expect(controller.handle(press("F10", { shiftKey: true }), false)).toBe(false);
      expect(controller.handle(press("Escape"), false)).toBe(false);
    });

    it("lets a focused button keep Enter", () => {
      const button = document.createElement("button");
      expect(controller.handle(press("Enter", {}, button), false)).toBe(false);
      expect(library.playFocusedRow).not.toHaveBeenCalled();
    });

    it("Shift+F10 and the context-menu key open the row menu", () => {
      expect(controller.handle(press("F10", { shiftKey: true }), false)).toBe(true);
      expect(controller.handle(press("ContextMenu"), false)).toBe(true);
      expect(library.openRowMenu).toHaveBeenCalledTimes(2);
    });

    it("plain F10 does nothing", () => {
      expect(controller.handle(press("F10"), false)).toBe(false);
    });

    it("Esc dismisses menus and the selection", () => {
      expect(controller.handle(press("Escape"), false)).toBe(true);
      expect(library.dismiss).toHaveBeenCalledTimes(1);
    });

    it("none fire while focus is in a text field", () => {
      for (const init of [
        ["f", { ctrlKey: true }],
        ["Enter", {}],
        ["Escape", {}],
      ] as const) {
        expect(controller.handle(press(init[0], init[1]), true)).toBe(false);
      }
      expect(library.focusSearch).not.toHaveBeenCalled();
      expect(library.playFocusedRow).not.toHaveBeenCalled();
      expect(library.dismiss).not.toHaveBeenCalled();
    });
  });

  it("Ctrl+Comma opens settings by physical key, so the Persian layout works too", () => {
    expect(controller.handle(press("،", { code: "Comma", ctrlKey: true }), false)).toBe(true);
    expect(controller.handle(press(",", { code: "Comma", ctrlKey: true }), false)).toBe(true);
    expect(navigation.openSettings).toHaveBeenCalledTimes(2);
  });

  it("a plain comma does not open settings", () => {
    expect(controller.handle(press(",", { code: "Comma" }), false)).toBe(false);
    expect(navigation.openSettings).not.toHaveBeenCalled();
  });

  it("Ctrl+Q quits by physical key, so the Persian layout works too", () => {
    expect(controller.handle(press("ض", { code: "KeyQ", ctrlKey: true }), false)).toBe(true);
    expect(controller.handle(press("q", { code: "KeyQ", ctrlKey: true }), false)).toBe(true);
    expect(app.quit).toHaveBeenCalledTimes(2);
  });

  it("Ctrl+Q quits even while focus is in a text field", () => {
    expect(controller.handle(press("q", { code: "KeyQ", ctrlKey: true }), true)).toBe(true);
    expect(app.quit).toHaveBeenCalledTimes(1);
  });

  it("a plain Q or Ctrl+Shift+Q does not quit", () => {
    expect(controller.handle(press("q", { code: "KeyQ" }), false)).toBe(false);
    expect(
      controller.handle(press("Q", { code: "KeyQ", ctrlKey: true, shiftKey: true }), false),
    ).toBe(false);
    expect(app.quit).not.toHaveBeenCalled();
  });
});
