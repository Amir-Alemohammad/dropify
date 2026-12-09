import type { UiPrefs } from "./generated/UiPrefs";
import type { SortKey, ViewRoute } from "./view";

/** Where the remembered preferences are read and written. */
export interface UiPrefsStorage {
  load(): Promise<UiPrefs>;
  save(ui: UiPrefs): Promise<void>;
}

/** A one-shot timer, injected so tests can fire it by hand. */
export interface PrefsTimer {
  schedule(callback: () => void, delayMs: number): number;
  cancel(handle: number): void;
}

/** The part of the UI state that survives a restart. */
export interface RememberedUi {
  view: ViewRoute;
  sorts: Partial<Record<ViewRoute, SortKey>>;
  scrolls: Partial<Record<ViewRoute, number>>;
}
