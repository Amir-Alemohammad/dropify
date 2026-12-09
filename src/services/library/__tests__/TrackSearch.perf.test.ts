import { describe, expect, it } from "vitest";
import { SEARCH_BUDGET_MS } from "../../../constants/views";
import { TrackSearch } from "../TrackSearch";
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

describe("TrackSearch performance (AC-006-7)", () => {
  it(`filters ${TRACK_COUNT} tracks under ${SEARCH_BUDGET_MS} ms per keystroke`, () => {
    const tracks = generateTracks(TRACK_COUNT);
    const buildStart = performance.now();
    const search = new TrackSearch(tracks);
    const buildMs = performance.now() - buildStart;

    const timings: number[] = [];
    for (const query of QUERIES) {
      for (let length = 1; length <= query.length; length++) {
        const start = performance.now();
        search.filter(tracks, query.slice(0, length));
        timings.push(performance.now() - start);
      }
    }

    const worst = Math.max(...timings);
    const average = timings.reduce((sum, ms) => sum + ms, 0) / timings.length;
    console.log(
      `perf: build=${buildMs.toFixed(2)}ms keystrokes=${timings.length} worst=${worst.toFixed(3)}ms avg=${average.toFixed(3)}ms`,
    );
    expect(worst).toBeLessThan(SEARCH_BUDGET_MS);
  });
});
