import { describe, expect, it } from "vitest";
import { TrackSearch } from "../TrackSearch";
import { makeTrack } from "./trackFixture";

const tracks = [
  makeTrack(1, { title: "Sorkh", artist: "Namdar", file_name: "a.mp3" }),
  makeTrack(2, { title: "Other", artist: "Ario", file_name: "Namdar_Mix-2.mp3" }),
  makeTrack(3, { title: "فارسی", artist: null, album: "Night Album", file_name: "c.mp3" }),
  makeTrack(4, { title: "می‌خواهم", artist: "X", file_name: "d.mp3" }),
];

const ids = (found: { id: number }[]) => found.map((track) => track.id);

describe("TrackSearch", () => {
  const search = new TrackSearch(tracks);

  it("matches namdar by artist and by raw file name (AC-006-2)", () => {
    expect(ids(search.filter(tracks, "namdar"))).toEqual([1, 2]);
  });

  it("finds a Persian ی title from an Arabic ي query (AC-006-3)", () => {
    expect(ids(search.filter(tracks, "فارسي"))).toEqual([3]);
  });

  it("finds a ZWNJ title from a query with a plain space (AC-006-3)", () => {
    expect(ids(search.filter(tracks, "می خواهم"))).toEqual([4]);
  });

  it("requires every query word, in any order, across fields", () => {
    expect(ids(search.filter(tracks, "namdar sorkh"))).toEqual([1]);
    expect(ids(search.filter(tracks, "sorkh namdar"))).toEqual([1]);
    expect(ids(search.filter(tracks, "namdar ario"))).toEqual([2]);
  });

  it("matches album text", () => {
    expect(ids(search.filter(tracks, "night"))).toEqual([3]);
  });

  it("returns the input unchanged for an empty or blank query", () => {
    expect(search.filter(tracks, "")).toBe(tracks);
    expect(search.filter(tracks, "  ")).toBe(tracks);
  });

  it("keeps input order and searches only the given subset", () => {
    const reversed = [tracks[1], tracks[0]];
    expect(ids(search.filter(reversed, "namdar"))).toEqual([2, 1]);
    expect(ids(search.filter([tracks[0]], "namdar"))).toEqual([1]);
  });

  it("reuses one instance per tracks reference and rebuilds for a new one", () => {
    expect(TrackSearch.forLibrary(tracks)).toBe(TrackSearch.forLibrary(tracks));
    expect(TrackSearch.forLibrary([...tracks])).not.toBe(TrackSearch.forLibrary(tracks));
  });
});
