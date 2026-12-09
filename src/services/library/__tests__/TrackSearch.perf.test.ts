import { describe, expect, it } from "vitest";
import type { Track } from "../../../types/generated/Track";
import { SEARCH_BUDGET_MS } from "../../../constants/views";
import type { SortKey, ViewSpec } from "../../../types/view";
import { TrackSearch } from "../TrackSearch";
import { TrackSorter } from "../TrackSorter";
import { ViewFilter } from "../ViewFilter";
import { VisibleTracks } from "../VisibleTracks";
import { generateTracks } from "./fixtures/generateTracks";

const TRACK_COUNT = 2000;
const QUERIES = [
  "midnight",
  "river",
  "Example",
  "golden",
  "echo",
  "summer",
  "city",
  "Example",
  "dream",
  "wolf",
  "پیشرو",
  "بهار",
  "دلتنگی",
  "شب",
  "عشق",
  "تهران",
  "کوچه",
  "باران",
  "Example",
  "ستاره خانه",
];

const VIEW: ViewSpec = { id: "artist", artist: "Example" };
const SORTS: readonly SortKey[] = ["title", "artist"];

interface Timing {
  filter: number;
  search: number;
  sort: number;
  total: number;
}

function time<T>(work: () => T): [T, number] {
  const start = performance.now();
  const result = work();
  return [result, performance.now() - start];
}

/** One keystroke of the real pipeline, each step timed on its own. */
function keystroke(
  library: readonly Track[],
  query: string,
  sort: SortKey,
  sorter: TrackSorter,
  filter: ViewFilter,
): Timing {
  const [inView, filterMs] = time(() => filter.apply(library, VIEW));
  const [found, searchMs] = time(() => TrackSearch.forLibrary(library).filter(inView, query));
  const [, sortMs] = time(() => sorter.sort(found, sort));
  return { filter: filterMs, search: searchMs, sort: sortMs, total: filterMs + searchMs + sortMs };
}

const worstOf = (timings: Timing[], step: keyof Timing) =>
  Math.max(...timings.map((timing) => timing[step]));

describe("per-keystroke performance (AC-006-7)", () => {
  it(`filter, search and sort of ${TRACK_COUNT} tracks each stay under ${SEARCH_BUDGET_MS} ms`, () => {
    const library = generateTracks(TRACK_COUNT);
    const sorter = new TrackSorter();
    const filter = new ViewFilter();
    const timings: Timing[] = [];
    // The first call per sort pays for the cached keys (cold); the rest are warm.
    const cold = SORTS.map((sort) => keystroke(library, "m", sort, sorter, filter));

    for (const sort of SORTS) {
      for (const query of QUERIES) {
        for (let length = 1; length <= query.length; length++) {
          timings.push(keystroke(library, query.slice(0, length), sort, sorter, filter));
        }
      }
    }

    const report = (name: string, list: Timing[]) =>
      `${name}: filter=${worstOf(list, "filter").toFixed(2)} search=${worstOf(list, "search").toFixed(2)} sort=${worstOf(list, "sort").toFixed(2)} total=${worstOf(list, "total").toFixed(2)}ms`;
    console.log(
      `perf worst ${report("cold", cold)} | ${report("warm", timings)} (n=${timings.length})`,
    );
    for (const step of ["filter", "search", "sort", "total"] as const) {
      expect(worstOf([...cold, ...timings], step)).toBeLessThan(SEARCH_BUDGET_MS);
    }
  });

  it("VisibleTracks.compute, the real per-keystroke call, stays under the budget", () => {
    const library = generateTracks(TRACK_COUNT);
    const visible = new VisibleTracks();
    const timings: number[] = [];

    for (const query of QUERIES) {
      for (let length = 1; length <= query.length; length++) {
        const [, ms] = time(() =>
          visible.compute(library, "all", null, "title", query.slice(0, length)),
        );
        timings.push(ms);
      }
    }

    console.log(`perf compute worst=${Math.max(...timings).toFixed(2)}ms (cold included)`);
    expect(Math.max(...timings)).toBeLessThan(SEARCH_BUDGET_MS);
  });
});
