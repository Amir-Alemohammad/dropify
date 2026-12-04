import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import { INTERNAL_ERROR_CODE } from "../constants/errors";
import type { AppErrorPayload } from "../types/generated/AppErrorPayload";

/** The only place the UI talks to the Rust core. Failures always surface as `AppErrorPayload`. */
export class TauriBridge {
  static async invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    try {
      return await invoke<T>(command, args);
    } catch (failure) {
      throw TauriBridge.toPayload(failure);
    }
  }

  /** Subscribes to a core event; resolves to the function that unsubscribes. */
  static async listen<T>(event: string, handler: (payload: T) => void): Promise<() => void> {
    return listen<T>(event, (message) => handler(message.payload));
  }

  /** URL the webview can load for a file inside the asset protocol scope (the cover cache). */
  static assetUrl(path: string): string {
    return convertFileSrc(path);
  }

  /** Any failure as an `AppErrorPayload`; a payload from the core passes through unchanged. */
  static toPayload(failure: unknown): AppErrorPayload {
    if (TauriBridge.isPayload(failure)) {
      return failure;
    }
    const message = failure instanceof Error ? failure.message : String(failure);
    return { code: INTERNAL_ERROR_CODE, message };
  }

  private static isPayload(value: unknown): value is AppErrorPayload {
    if (typeof value !== "object" || value === null) {
      return false;
    }
    const candidate = value as Record<string, unknown>;
    return typeof candidate.code === "string" && typeof candidate.message === "string";
  }
}
