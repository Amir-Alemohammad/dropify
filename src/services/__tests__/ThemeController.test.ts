import { beforeEach, describe, expect, it } from "vitest";

import type { ThemeChoice } from "../../types/generated/ThemeChoice";
import type { ThemeSource } from "../../types/theme";
import { ThemeController } from "../ThemeController";

class FakeThemeSource implements ThemeSource {
  handler: ((choice: ThemeChoice) => void) | null = null;
  unsubscribed = false;

  constructor(private readonly saved: ThemeChoice) {}

  async loadTheme(): Promise<ThemeChoice> {
    return this.saved;
  }

  async onThemeChanged(handler: (choice: ThemeChoice) => void): Promise<() => void> {
    this.handler = handler;
    return () => {
      this.unsubscribed = true;
    };
  }
}

describe("ThemeController", () => {
  let root: HTMLElement;

  beforeEach(() => {
    root = document.createElement("html");
  });

  it("leaves no data-theme on System", () => {
    root.setAttribute("data-theme", "dark");
    new ThemeController(root, new FakeThemeSource("System")).apply("System");
    expect(root.hasAttribute("data-theme")).toBe(false);
  });

  it("sets light on Light", () => {
    new ThemeController(root, new FakeThemeSource("System")).apply("Light");
    expect(root.getAttribute("data-theme")).toBe("light");
  });

  it("sets dark on Dark", () => {
    new ThemeController(root, new FakeThemeSource("System")).apply("Dark");
    expect(root.getAttribute("data-theme")).toBe("dark");
  });

  it("applies the saved choice on start", async () => {
    await new ThemeController(root, new FakeThemeSource("Dark")).start();
    expect(root.getAttribute("data-theme")).toBe("dark");
  });

  it("re-applies when the theme changes", async () => {
    const source = new FakeThemeSource("Light");
    await new ThemeController(root, source).start();
    source.handler?.("Dark");
    expect(root.getAttribute("data-theme")).toBe("dark");
    source.handler?.("System");
    expect(root.hasAttribute("data-theme")).toBe(false);
  });

  it("returns the unsubscribe function from start", async () => {
    const source = new FakeThemeSource("System");
    const stop = await new ThemeController(root, source).start();
    stop();
    expect(source.unsubscribed).toBe(true);
  });
});
