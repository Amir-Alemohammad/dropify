import { TauriBridge } from "./TauriBridge";

export class AppService {
  static version(): Promise<string> {
    return TauriBridge.invoke<string>("app_version");
  }
}
