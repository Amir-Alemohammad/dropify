import type { PrefsTimer } from "../types/uiPrefs";

export class BrowserTimer implements PrefsTimer {
  schedule(callback: () => void, delayMs: number): number {
    return window.setTimeout(callback, delayMs);
  }

  cancel(handle: number): void {
    window.clearTimeout(handle);
  }
}
