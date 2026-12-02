import { beforeEach, describe, expect, it, vi } from "vitest";

import type { ThemeChoice } from "../../types/generated/ThemeChoice";
import type { ThemeSource } from "../../types/theme";
import { ThemeController } from "../ThemeController";

class FakeThemeSource implements ThemeSource {
  handler: ((choice: ThemeChoice) => void) | null = null;
  unsubscribed = false;

  loadFailure: Error | null = null;
  subscribeFailure: Error | null = null;
  releaseLoad: (() => void) | null = null;
  holdLoad = false;

  constructor(private readonly saved: ThemeChoice) {}

  async loadTheme(): Promise<ThemeChoice> {
    if (this.loadFailure) {
      throw this.loadFailure;
    }
    if (this.holdLoad) {
      await new Promise<void>((resolve) => {
        this.releaseLoad = resolve;
      });
    }
    return this.saved;
  }

  async onThemeChanged(handler: (choice: ThemeChoice) => void): Promise<() => void> {
    if (this.subscribeFailure) {
      throw this.subscribeFailure;
    }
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

  it("falls back to System and logs when loading fails", async () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    root.setAttribute("data-theme", "dark");
    const source = new FakeThemeSource("Dark");
    source.loadFailure = new Error("boom");
    await expect(new ThemeController(root, source).start()).resolves.toBeTypeOf("function");
    expect(root.hasAttribute("data-theme")).toBe(false);
    expect(error).toHaveBeenCalledOnce();
    error.mockRestore();
  });

  it("still applies the saved theme when subscribing fails", async () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    const source = new FakeThemeSource("Dark");
    source.subscribeFailure = new Error("no events");
    const stop = await new ThemeController(root, source).start();
    expect(root.getAttribute("data-theme")).toBe("dark");
    expect(() => stop()).not.toThrow();
    expect(error).toHaveBeenCalledOnce();
    error.mockRestore();
  });

  it("ignores a stale loaded theme once a change was applied", async () => {
    const source = new FakeThemeSource("Light");
    source.holdLoad = true;
    const started = new ThemeController(root, source).start();
    await vi.waitFor(() => expect(source.releaseLoad).not.toBeNull());
    source.handler?.("Dark");
    source.releaseLoad?.();
    await started;
    expect(root.getAttribute("data-theme")).toBe("dark");
  });
});
