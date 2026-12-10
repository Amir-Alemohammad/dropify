import { UI_PREFS_SAVE_INTERVAL_MS } from "../constants/uiPrefs";
import { useUiStore } from "../state/useUiStore";
import type { PrefsTimer, RememberedUi, UiPrefsStorage } from "../types/uiPrefs";
import { UiPrefsCodec } from "./UiPrefsCodec";

/**
 * Restores the last view, the sort per view and the scroll per view at start, then saves them
 * as they change: at most one write per `UI_PREFS_SAVE_INTERVAL_MS`, and at once on `pagehide` or when the page becomes hidden.
 */
export class UiPrefsService {
  private timer: number | null = null;

  constructor(
    private readonly storage: UiPrefsStorage,
    private readonly timers: PrefsTimer,
    private readonly page: Pick<Window, "addEventListener" | "removeEventListener">,
  ) {}

  /**
   * Restores, then follows the UI state; resolves to the function that stops following.
   * Never rejects. If the saved preferences cannot be read nothing is followed, so the
   * defaults the UI started with cannot overwrite them.
   */
  async start(): Promise<() => void> {
    try {
      useUiStore.setState(UiPrefsCodec.decode(await this.storage.load()));
    } catch (failure) {
      console.error("Saved view settings could not be loaded.", failure);
      return () => {};
    } finally {
      // Lists wait for this before restoring their scroll, so it must be raised on failure too.
      useUiStore.getState().markPrefsLoaded();
    }
    return this.follow();
  }

  private follow(): () => void {
    const flush = () => this.flush();
    const flushWhenHidden = () => {
      if (document.visibilityState === "hidden") {
        this.flush();
      }
    };
    const unsubscribe = useUiStore.subscribe((state, previous) => {
      if (this.changed(state, previous)) {
        this.schedule();
      }
    });
    this.page.addEventListener("pagehide", flush);
    this.page.addEventListener("visibilitychange", flushWhenHidden);
    return () => {
      unsubscribe();
      this.page.removeEventListener("pagehide", flush);
      this.page.removeEventListener("visibilitychange", flushWhenHidden);
      this.flush();
    };
  }

  private changed(state: RememberedUi, previous: RememberedUi): boolean {
    return (
      state.view !== previous.view ||
      state.sorts !== previous.sorts ||
      state.scrolls !== previous.scrolls
    );
  }

  /** The first change opens the window; later ones ride along, so a long scroll cannot starve a write. */
  private schedule(): void {
    if (this.timer === null) {
      this.timer = this.timers.schedule(() => this.write(), UI_PREFS_SAVE_INTERVAL_MS);
    }
  }

  private flush(): void {
    if (this.timer !== null) {
      this.timers.cancel(this.timer);
      this.write();
    }
  }

  private write(): void {
    this.timer = null;
    this.storage
      .save(UiPrefsCodec.encode(useUiStore.getState()))
      .catch((failure) => console.error("View settings could not be saved.", failure));
  }
}
