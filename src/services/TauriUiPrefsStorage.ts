import type { UiPrefs } from "../types/generated/UiPrefs";
import type { UiPrefsStorage } from "../types/uiPrefs";
import { SettingsService } from "./SettingsService";

/** Stores the preferences in the core's settings, through the command that touches only them. */
export class TauriUiPrefsStorage implements UiPrefsStorage {
  async load(): Promise<UiPrefs> {
    return (await SettingsService.get()).ui;
  }

  async save(ui: UiPrefs): Promise<void> {
    await SettingsService.updateUi(ui);
  }
}
