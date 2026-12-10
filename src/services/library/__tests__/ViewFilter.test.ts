import { describe, expect, it } from "vitest";
import { ViewFilter } from "../ViewFilter";
import { DAY_S, NOW_MS, NOW_S, makeTrack, twentyTracks } from "./trackFixture";

const filter = new ViewFilter(() => NOW_MS);
const ids = (tracks: { id: number }[]) => tracks.map((track) => track.id);

describe("ViewFilter", () => {
  const tracks = twentyTracks();

  it("all keeps every track", () => {
    expect(filter.apply(tracks, { id: "all" })).toHaveLength(20);
  });

  it("recent keeps tracks first seen within 30 days", () => {
    expect(ids(filter.apply(tracks, { id: "recent" }))).toEqual([1, 2, 3, 4, 5, 6, 7, 8]);
  });

  it("recent includes exactly 30 days and excludes older", () => {
    const edge = makeTrack(1, { first_seen_at: NOW_S - 30 * DAY_S });
    const old = makeTrack(2, { first_seen_at: NOW_S - 30 * DAY_S - 1 });
    expect(ids(filter.apply([edge, old], { id: "recent" }))).toEqual([1]);
  });

  it("liked keeps liked tracks", () => {
    expect(ids(filter.apply(tracks, { id: "liked" }))).toEqual([7, 14]);
  });

  it("needsTags keeps tracks that need tags", () => {
    expect(ids(filter.apply(tracks, { id: "needsTags" }))).toEqual([5, 10, 15, 20]);
  });

  it("artist matches spelling variants after normalization", () => {
    expect(ids(filter.apply(tracks, { id: "artist", artist: "Sara  VAHDAT" }))).toEqual([
      1, 2, 3, 4, 5,
    ]);
  });

  it("playlist keeps only the passed ids, in the passed order", () => {
    expect(ids(filter.apply(tracks, { id: "playlist", trackIds: [9, 3, 99] }))).toEqual([9, 3]);
  });

  it("artist view matches nothing for null or empty artists", () => {
    const list = [makeTrack(1, { artist: null }), makeTrack(2, { artist: "" })];
    expect(filter.apply(list, { id: "artist", artist: "" })).toEqual([]);
    expect(filter.apply(list, { id: "artist", artist: "X" })).toEqual([]);
  });
});
