import { SORT_KEYS } from "../constants/sort";
import { DEFAULT_VIEW, VIEW_ROUTES } from "../constants/views";
import type { UiPrefs } from "../types/generated/UiPrefs";
import type { RememberedUi } from "../types/uiPrefs";
import type { SortKey, ViewRoute } from "../types/view";
import { SortPolicy } from "./library/SortPolicy";

/** Turns the stored preferences into UI state and back, dropping values the app no longer knows. */
export class UiPrefsCodec {
  static decode(stored: UiPrefs): RememberedUi {
    return {
      view: this.decodeView(stored.last_view),
      sorts: this.sortableOnly(
        this.pick(stored.sort_by_view, (value): value is SortKey =>
          (SORT_KEYS as readonly unknown[]).includes(value),
        ),
      ),
      scrolls: this.pick(stored.scroll_by_view, (value): value is number => Number.isFinite(value)),
    };
  }

  /** The artist or playlist itself is not remembered, so those views are saved as a parent view. */
  static encode(remembered: RememberedUi): UiPrefs {
    return {
      last_view: this.encodeView(remembered.view),
      sort_by_view: { ...remembered.sorts } as Record<string, string>,
      scroll_by_view: { ...remembered.scrolls } as Record<string, number>,
    };
  }

  /** The Artist view is saved as Artists; a Playlist or Settings view as All tracks (nothing to reopen). */
  private static encodeView(view: ViewRoute): ViewRoute {
    if (view === "artist") {
      return "artists";
    }
    return view === "playlist" || view === "settings" ? DEFAULT_VIEW : view;
  }

  /** A stored view with no artist or playlist to show opens the view `encode` would have written. */
  private static decodeView(stored: string): ViewRoute {
    if (stored === "artist" || stored === "playlist") {
      return this.encodeView(stored);
    }
    return this.isRoute(stored) ? stored : DEFAULT_VIEW;
  }

  /** A view that keeps its own order (a playlist) has no sort to remember. */
  private static sortableOnly(sorts: Partial<Record<ViewRoute, SortKey>>) {
    return Object.fromEntries(
      Object.entries(sorts).filter(([route]) => SortPolicy.isSortable(route as ViewRoute)),
    ) as Partial<Record<ViewRoute, SortKey>>;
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
