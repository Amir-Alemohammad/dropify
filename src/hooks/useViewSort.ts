import { SortPolicy } from "../services/library/SortPolicy";
import { useUiStore } from "../state/useUiStore";
import type { SortKey, ViewRoute } from "../types/view";

/** The view's sort and how to change it. One path for the sort menu and the column headers, so they never disagree. */
export function useViewSort(route: ViewRoute): { sort: SortKey; setSort: (sort: SortKey) => void } {
  const sort = useUiStore((state) => state.sorts[route] ?? SortPolicy.defaultFor(route));
  const setSortFor = useUiStore((state) => state.setSort);
  return { sort, setSort: (next) => setSortFor(route, next) };
}
