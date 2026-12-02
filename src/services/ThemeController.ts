import { THEME_ATTRIBUTE, THEME_DARK, THEME_LIGHT } from "../constants/theme";
import type { ThemeChoice } from "../types/generated/ThemeChoice";
import type { ThemeSource } from "../types/theme";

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
      default:
        this.root.removeAttribute(THEME_ATTRIBUTE);
    }
  }

  /** Applies the saved choice, then follows changes; resolves to the function that stops following. */
  async start(): Promise<() => void> {
    const unsubscribe = await this.source.onThemeChanged((choice) => this.apply(choice));
    this.apply(await this.source.loadTheme());
    return unsubscribe;
  }
}
