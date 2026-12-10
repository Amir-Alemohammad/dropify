import type { AppLocations } from "../types/generated/AppLocations";
import { TauriBridge } from "./TauriBridge";

export class AppService {
  static version(): Promise<string> {
    return TauriBridge.invoke<string>("app_version");
  }

  static paths(): Promise<AppLocations> {
    return TauriBridge.invoke<AppLocations>("app_paths");
  }

  /** The message the core left for the window (a refused or failed open from the file manager), once. */
  static takePendingNotice(): Promise<string | null> {
    return TauriBridge.invoke<string | null>("take_pending_notice");
  }

  /** Saves the session and quits the app (FR-009-9). */
  static quit(): Promise<void> {
    return TauriBridge.invoke<void>("quit_app");
  }
}
