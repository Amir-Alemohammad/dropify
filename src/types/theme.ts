import type { ThemeChoice } from "./generated/ThemeChoice";

/** Where `ThemeController` reads the saved theme and hears about changes. */
export interface ThemeSource {
  loadTheme(): Promise<ThemeChoice>;
  /** Resolves to the function that unsubscribes. */
  onThemeChanged(handler: (choice: ThemeChoice) => void): Promise<() => void>;
}
