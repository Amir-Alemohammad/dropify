import type { AppLocations } from "../types/generated/AppLocations";
import { TauriBridge } from "./TauriBridge";

export class AppService {
  static version(): Promise<string> {
    return TauriBridge.invoke<string>("app_version");
  }

  static paths(): Promise<AppLocations> {
    return TauriBridge.invoke<AppLocations>("app_paths");
  }
}
