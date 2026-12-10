import type { Settings } from "../types/generated/Settings";
import type { SettingsPatch } from "../types/generated/SettingsPatch";
import type { UiPrefs } from "../types/generated/UiPrefs";
import { TauriBridge } from "./TauriBridge";

export class SettingsService {
  static get(): Promise<Settings> {
    return TauriBridge.invoke<Settings>("get_settings");
  }

  /**
   * Sends only the changed toggles/theme; the core merges them into the latest settings under
   * its lock, so two quick changes never revert each other. (Merging here would read a stale copy.)
   */
  static update(patch: SettingsPatch): Promise<Settings> {
    return TauriBridge.invoke<Settings>("update_settings_patch", { patch });
  }

  /** Saves only the UI preferences; the core keeps every other setting as it is. */
  static updateUi(ui: UiPrefs): Promise<Settings> {
    return TauriBridge.invoke<Settings>("update_ui_prefs", { ui });
  }
}
