import type { AppLocations } from "../types/generated/AppLocations";
import { TauriBridge } from "./TauriBridge";

export class AppService {
  static version(): Promise<string> {
    return TauriBridge.invoke<string>("app_version");
  }

  static paths(): Promise<AppLocations> {
    return TauriBridge.invoke<AppLocations>("app_paths");
  }

  /** Saves the session and quits the app (FR-009-9). */
  static quit(): Promise<void> {
    return TauriBridge.invoke<void>("quit_app");
  }
}
