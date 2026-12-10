import { EMPTY_LABELS } from "../constants/labels";
import type { ListRoute } from "../types/view";

export interface EmptyText {
  title: string;
  hint: string;
}

/** Picks the empty-state text: the search message while searching, else the view's own. */
export class EmptyCopy {
  static for(route: ListRoute, query: string): EmptyText {
    if (query.trim() === "") {
      return EMPTY_LABELS[route];
    }
    const search = route === "artists" ? EMPTY_LABELS.searchArtists : EMPTY_LABELS.search;
    return { title: search.title(query), hint: search.hint };
  }
}
