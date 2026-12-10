import { describe, expect, it } from "vitest";
import { ArtistGrouper } from "../ArtistGrouper";
import { makeTrack, twentyTracks } from "./trackFixture";

const grouper = new ArtistGrouper();

describe("ArtistGrouper", () => {
  it("merges spelling variants, sorts by count then name, counts unknown", () => {
    const { artists, unknownCount } = grouper.group(twentyTracks());
    expect(unknownCount).toBe(2);
    expect(artists.map((a) => [a.name, a.count])).toEqual([
      ["Sara Vahdat", 5],
      ["Hayedeh", 4],
      ["Ario", 3],
      ["Googoosh", 2],
      ["Mohsen Yeganeh", 2],
      ["Shadmehr", 2],
    ]);
  });

  it("merges Sara Vahdat and sara  vahdat into one group", () => {
    const tracks = [
      makeTrack(1, { artist: "Sara Vahdat" }),
      makeTrack(2, { artist: "sara  vahdat" }),
    ];
    expect(grouper.group(tracks).artists).toEqual([{ name: "Sara Vahdat", count: 2 }]);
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

  it("trims spellings before counting", () => {
    const tracks = [
      makeTrack(1, { artist: "Ario " }),
      makeTrack(2, { artist: "Ario" }),
      makeTrack(3, { artist: " Ario" }),
    ];
    expect(grouper.group(tracks).artists).toEqual([{ name: "Ario", count: 3 }]);
  });

  it("picks the same display spelling whatever the list order on a tie", () => {
    const a = makeTrack(1, { artist: "ario" });
    const b = makeTrack(2, { artist: "Ario" });
    expect(grouper.group([a, b]).artists).toEqual(grouper.group([b, a]).artists);
  });
});
