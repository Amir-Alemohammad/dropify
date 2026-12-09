import { QUEUE_OPEN_STORAGE_KEY } from "../constants/queue";

/** Remembers whether the queue drawer is open; storage that is missing or full is ignored. */
export class QueuePreference {
  static load(): boolean {
    try {
      return window.localStorage.getItem(QUEUE_OPEN_STORAGE_KEY) === "1";
    } catch {
      return false;
    }
  }

  static save(open: boolean): void {
    try {
      window.localStorage.setItem(QUEUE_OPEN_STORAGE_KEY, open ? "1" : "0");
    } catch {
      // The drawer simply starts closed next time.
    }
  }
}
