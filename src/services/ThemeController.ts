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
    let changed = false;
    let unsubscribe = () => {};
    try {
      unsubscribe = await this.source.onThemeChanged((choice) => {
        changed = true;
        this.apply(choice);
      });
      const saved = await this.source.loadTheme();
      if (!changed) {
        this.apply(saved);
      }
    } catch (failure) {
      console.error("Theme could not be loaded; following the system theme.", failure);
      if (!changed) {
        this.apply("System");
      }
    }
    return unsubscribe;
  }
}
