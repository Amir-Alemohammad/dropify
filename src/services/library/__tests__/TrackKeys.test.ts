import { afterEach, describe, expect, it, vi } from "vitest";
import { TextNormalizer } from "../TextNormalizer";
import { TrackKeys } from "../TrackKeys";
import { TrackSorter } from "../TrackSorter";
import { ViewFilter } from "../ViewFilter";
import { makeTrack } from "./trackFixture";

describe("TrackKeys", () => {
  afterEach(() => vi.restoreAllMocks());

  it("normalizes a track's title and artist, the title falling back to the file name", () => {
    const track = makeTrack(1, { title: null, file_name: "Ábe.mp3", artist: "ZED" });

    expect(TrackKeys.title(track)).toBe("abe.mp3");
    expect(TrackKeys.artist(track)).toBe("zed");
  });

  it("normalizes each key of a track once, however often it is asked", () => {
    const spy = vi.spyOn(TextNormalizer, "normalize");
    const track = makeTrack(2, { title: "A", artist: "B" });

    for (let i = 0; i < 5; i++) {
      TrackKeys.title(track);
      TrackKeys.artist(track);
    }

    expect(spy).toHaveBeenCalledTimes(2);
  });

  it("a track without an artist has the empty artist key", () => {
    expect(TrackKeys.artist(makeTrack(3, { artist: null }))).toBe("");
  });
});

describe("sorting and filtering share the cached keys", () => {
  afterEach(() => vi.restoreAllMocks());

  it.each(["added", "duration", "playCount"] as const)(
    "%s never normalizes any text",
    (key) => {
      const spy = vi.spyOn(TextNormalizer, "normalize");
      const list = [makeTrack(10), makeTrack(11), makeTrack(12)];

      new TrackSorter().sort(list, key);

      expect(spy).not.toHaveBeenCalled();
    },
  );

  it("a second text sort of the same tracks does not normalize again", () => {
    const list = [makeTrack(20), makeTrack(21), makeTrack(22)];
    new TrackSorter().sort(list, "artist");
    new TrackSorter().sort(list, "title");
    const spy = vi.spyOn(TextNormalizer, "normalize");

    new TrackSorter().sort(list, "artist");
    new TrackSorter().sort(list, "title");

    expect(spy).not.toHaveBeenCalled();
  });

  it("the artist view reuses the artist keys the sort already made", () => {
    const list = [makeTrack(30, { artist: "Zed" }), makeTrack(31, { artist: "Amir" })];
    new TrackSorter().sort(list, "artist");
    const spy = vi.spyOn(TextNormalizer, "normalize");

    const shown = new ViewFilter().apply(list, { id: "artist", artist: "amir" });

    expect(shown.map((track) => track.id)).toEqual([31]);
    expect(spy).toHaveBeenCalledTimes(1); // only the wanted name
  });
});
