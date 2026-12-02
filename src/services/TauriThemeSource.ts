import { SETTINGS_CHANGED } from "../constants/events";
import type { Settings } from "../types/generated/Settings";
import type { ThemeChoice } from "../types/generated/ThemeChoice";
import type { ThemeSource } from "../types/theme";
import { SettingsService } from "./SettingsService";
import { TauriBridge } from "./TauriBridge";

/** Theme source backed by the core's saved settings and `settings:changed` event. */
export class TauriThemeSource implements ThemeSource {
  async loadTheme(): Promise<ThemeChoice> {
    return (await SettingsService.get()).theme;
  }

  onThemeChanged(handler: (choice: ThemeChoice) => void): Promise<() => void> {
    return TauriBridge.listen<Settings>(SETTINGS_CHANGED, (settings) => handler(settings.theme));
  }
}
