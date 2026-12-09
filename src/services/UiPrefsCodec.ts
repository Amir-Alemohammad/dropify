import { SORT_KEYS } from "../constants/sort";
import { DEFAULT_VIEW, VIEW_ROUTES } from "../constants/views";
import type { UiPrefs } from "../types/generated/UiPrefs";
import type { RememberedUi } from "../types/uiPrefs";
import type { SortKey, ViewRoute } from "../types/view";

/** Turns the stored preferences into UI state and back, dropping values the app no longer knows. */
export class UiPrefsCodec {
  static decode(stored: UiPrefs): RememberedUi {
    return {
      view: this.decodeView(stored.last_view),
      sorts: this.pick(stored.sort_by_view, (value): value is SortKey =>
        (SORT_KEYS as readonly unknown[]).includes(value),
      ),
      scrolls: this.pick(stored.scroll_by_view, (value): value is number => Number.isFinite(value)),
    };
  }

  /** The artist itself is not remembered, so the Artist view is saved as its parent, Artists. */
  static encode(remembered: RememberedUi): UiPrefs {
    return {
      last_view: remembered.view === "artist" ? "artists" : remembered.view,
      sort_by_view: { ...remembered.sorts } as Record<string, string>,
      scroll_by_view: { ...remembered.scrolls } as Record<string, number>,
    };
  }

  /** A stored Artist view has no artist to show, so it opens the Artists grid like `encode` writes. */
  private static decodeView(stored: string): ViewRoute {
    if (stored === "artist") {
      return "artists";
    }
    return this.isRoute(stored) ? stored : DEFAULT_VIEW;
  }

  private static isRoute(value: string): value is ViewRoute {
    return (VIEW_ROUTES as readonly string[]).includes(value);
  }

  private static pick<T>(
    stored: Record<string, unknown>,
    isValid: (value: unknown) => value is T,
  ): Partial<Record<ViewRoute, T>> {
    const picked: Partial<Record<ViewRoute, T>> = {};
    for (const [key, value] of Object.entries(stored)) {
      if (this.isRoute(key) && isValid(value)) {
        picked[key] = value as T;
      }
    }
    return picked;
  }
}
