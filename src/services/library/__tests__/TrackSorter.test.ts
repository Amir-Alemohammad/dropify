import { describe, expect, it } from "vitest";
import { TrackSorter } from "../TrackSorter";
import { makeTrack } from "./trackFixture";

const sorter = new TrackSorter();
const ids = (tracks: { id: number }[]) => tracks.map((track) => track.id);

describe("TrackSorter", () => {
  it("added: newest first", () => {
    const list = [
      makeTrack(1, { first_seen_at: 10 }),
      makeTrack(2, { first_seen_at: 30 }),
      makeTrack(3, { first_seen_at: 20 }),
    ];
    expect(ids(sorter.sort(list, "added"))).toEqual([2, 3, 1]);
  });

  it("liked: most recently liked first", () => {
    const list = [
      makeTrack(1, { liked: true, liked_at: 10 }),
      makeTrack(2, { liked: true, liked_at: 30 }),
      makeTrack(3, { liked: true, liked_at: 20 }),
    ];
    expect(ids(sorter.sort(list, "liked"))).toEqual([2, 3, 1]);
  });

  it("title: natural, case and diacritic blind order", () => {
    const list = [
      makeTrack(1, { title: "Track 10" }),
      makeTrack(2, { title: "track 2" }),
      makeTrack(3, { title: "Ábe" }),
    ];
    expect(ids(sorter.sort(list, "title"))).toEqual([3, 2, 1]);
  });

  it("title: Persian digits and yeh variants compare as normalized", () => {
    const list = [makeTrack(1, { title: "آهنگ ۱۰" }), makeTrack(2, { title: "آهنگ ۲" })];
    expect(ids(sorter.sort(list, "title"))).toEqual([2, 1]);
  });

  it("title falls back to the file name", () => {
    const list = [makeTrack(1, { title: null, file_name: "b.mp3" }), makeTrack(2, { title: "a" })];
    expect(ids(sorter.sort(list, "title"))).toEqual([2, 1]);
  });

  it("artist: A-Z with unknown artists last", () => {
    const list = [
      makeTrack(1, { artist: null }),
      makeTrack(2, { artist: "Zed" }),
      makeTrack(3, { artist: "  " }),
      makeTrack(4, { artist: "amir" }),
    ];
    const sorted = ids(sorter.sort(list, "artist"));
    expect(sorted.slice(0, 2)).toEqual([4, 2]);
    expect(sorted.slice(2).sort()).toEqual([1, 3]);
  });

  it("artist ties break on title", () => {
    const list = [
      makeTrack(1, { artist: "X", title: "b" }),
      makeTrack(2, { artist: "x", title: "a" }),
    ];
    expect(ids(sorter.sort(list, "artist"))).toEqual([2, 1]);
  });

  it("duration: longest first", () => {
    const list = [
      makeTrack(1, { duration_ms: 5 }),
      makeTrack(2, { duration_ms: 90 }),
      makeTrack(3, { duration_ms: 40 }),
    ];
    expect(ids(sorter.sort(list, "duration"))).toEqual([2, 3, 1]);
  });

  it("playCount: most played first", () => {
    const list = [
      makeTrack(1, { play_count: 1 }),
      makeTrack(2, { play_count: 9 }),
      makeTrack(3, { play_count: 4 }),
    ];
    expect(ids(sorter.sort(list, "playCount"))).toEqual([2, 3, 1]);
  });

  it("duration and playCount ties keep list order", () => {
    const list = [
      makeTrack(1, { duration_ms: 5, play_count: 2 }),
      makeTrack(2, { duration_ms: 5, play_count: 2 }),
    ];
    expect(ids(sorter.sort(list, "duration"))).toEqual([1, 2]);
    expect(ids(sorter.sort(list, "playCount"))).toEqual([1, 2]);
  });

  it("does not mutate its input", () => {
    const list = [makeTrack(1, { play_count: 1 }), makeTrack(2, { play_count: 9 })];
    sorter.sort(list, "playCount");
    expect(ids(list)).toEqual([1, 2]);
  });
});
