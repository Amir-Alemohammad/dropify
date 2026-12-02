import { THEME_ATTRIBUTE, THEME_DARK, THEME_LIGHT } from "../constants/theme";
import type { ThemeChoice } from "../types/generated/ThemeChoice";
import type { ThemeSource } from "../types/theme";
import { assertNever } from "../utils/assertNever";

/** Keeps the root element's `data-theme` in line with the saved theme choice. */
export class ThemeController {
  constructor(
    private readonly root: HTMLElement,
    private readonly source: ThemeSource,
  ) {}

  /** System removes the attribute so the stylesheet follows the OS color scheme. */
  apply(choice: ThemeChoice): void {
    switch (choice) {
      case "Light":
        this.root.setAttribute(THEME_ATTRIBUTE, THEME_LIGHT);
        break;
      case "Dark":
        this.root.setAttribute(THEME_ATTRIBUTE, THEME_DARK);
        break;
      case "System":
        this.root.removeAttribute(THEME_ATTRIBUTE);
        break;
      default:
        return assertNever(choice);
    }
  }

  /**
   * Applies the saved choice, then follows changes; resolves to the function that stops following.
   * Never rejects: on failure it logs and falls back to System so the app stays usable.
   */
  async start(): Promise<() => void> {
    const state = { changed: false };
    const unsubscribe = await this.follow(state);
    await this.applySaved(state);
    return unsubscribe;
  }

  /** A failed subscription is logged and leaves the saved theme still applied. */
  private async follow(state: { changed: boolean }): Promise<() => void> {
    try {
      return await this.source.onThemeChanged((choice) => {
        state.changed = true;
        this.apply(choice);
      });
    } catch (failure) {
      console.error("Theme changes cannot be followed.", failure);
      return () => {};
    }
  }

  /** A change that arrived while loading wins over the older saved value. */
  private async applySaved(state: { changed: boolean }): Promise<void> {
    try {
      const saved = await this.source.loadTheme();
      if (!state.changed) {
        this.apply(saved);
      }
    } catch (failure) {
      console.error("Theme could not be loaded; following the system theme.", failure);
      if (!state.changed) {
        this.apply("System");
      }
    }
  }
}
