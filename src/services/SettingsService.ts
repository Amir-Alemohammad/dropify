import type { Settings } from "../types/generated/Settings";
import type { UiPrefs } from "../types/generated/UiPrefs";
import { TauriBridge } from "./TauriBridge";

export class SettingsService {
  static get(): Promise<Settings> {
    return TauriBridge.invoke<Settings>("get_settings");
  }

  /** Saves `patch` on top of the current settings. The watched folder only changes through choose_folder. */
  static async update(patch: Partial<Settings>): Promise<Settings> {
    const settings = { ...(await SettingsService.get()), ...patch };
    return TauriBridge.invoke<Settings>("update_settings", { settings });
  }

  /** Saves only the UI preferences; the core keeps every other setting as it is. */
  static updateUi(ui: UiPrefs): Promise<Settings> {
    return TauriBridge.invoke<Settings>("update_ui_prefs", { ui });
  }
}
