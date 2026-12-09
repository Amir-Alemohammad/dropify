import { describe, expect, it } from "vitest";
import { ArtistGrouper } from "../ArtistGrouper";
import { makeTrack, twentyTracks } from "./trackFixture";

const grouper = new ArtistGrouper();

describe("ArtistGrouper", () => {
  it("merges spelling variants, sorts by count then name, counts unknown", () => {
    const { artists, unknownCount } = grouper.group(twentyTracks());
    expect(unknownCount).toBe(2);
    expect(artists.map((a) => [a.name, a.count])).toEqual([
      ["Example", 5],
      ["Hayedeh", 4],
      ["Ebi", 3],
      ["Googoosh", 2],
      ["Mohsen Yeganeh", 2],
      ["Shadmehr", 2],
    ]);
  });

  it("merges Example and Example into one group", () => {
    const tracks = [
      makeTrack(1, { artist: "Example" }),
      makeTrack(2, { artist: "Example" }),
    ];
    expect(grouper.group(tracks).artists).toEqual([{ name: "Example", count: 2 }]);
  });

  it("merges Arabic and Persian letter variants", () => {
    const tracks = [
      makeTrack(1, { artist: "علي" }),
      makeTrack(2, { artist: "علی" }),
      makeTrack(3, { artist: "علی" }),
    ];
    expect(grouper.group(tracks).artists).toEqual([{ name: "علی", count: 3 }]);
  });

  it("treats blank artists as unknown", () => {
    const tracks = [makeTrack(1, { artist: null }), makeTrack(2, { artist: "   " })];
    expect(grouper.group(tracks)).toEqual({ artists: [], unknownCount: 2 });
  });
});
