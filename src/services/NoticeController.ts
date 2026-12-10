import { NOTICE_PENDING } from "../constants/events";
import { AppService } from "./AppService";
import { TauriBridge } from "./TauriBridge";

/**
 * Shows the notices the core leaves for the window. A window that is still loading misses the
 * event, so the notice is also taken once at start; whichever comes first takes it, so it
 * shows once.
 */
export class NoticeController {
  constructor(private readonly show: (text: string) => void) {}

  async start(): Promise<() => void> {
    const unlisten = await TauriBridge.listen<void>(NOTICE_PENDING, () => void this.take());
    await this.take();
    return unlisten;
  }

  private async take(): Promise<void> {
    const message = await AppService.takePendingNotice().catch(() => null);
    if (message !== null) {
      this.show(message);
    }
  }
}
