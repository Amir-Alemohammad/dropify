import type { Settings } from "../types/generated/Settings";
import { TauriBridge } from "./TauriBridge";

export class SettingsService {
  static get(): Promise<Settings> {
    return TauriBridge.invoke<Settings>("get_settings");
  }

  static update(settings: Settings): Promise<Settings> {
    return TauriBridge.invoke<Settings>("update_settings", { settings });
  }
}
