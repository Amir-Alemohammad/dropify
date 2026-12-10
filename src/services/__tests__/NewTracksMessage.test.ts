import { describe, expect, it } from "vitest";

import { NewTracksMessage } from "../NewTracksMessage";
import { makeTrack } from "../library/__tests__/trackFixture";

describe("NewTracksMessage", () => {
  it("names a single track with its artist", () => {
    const track = makeTrack(1, { title: "Song", artist: "Singer" });

    expect(NewTracksMessage.build([track])).toBe("New from Telegram: Song — Singer");
  });

  it("shows the file name and a hint for a track that needs tags", () => {
    const track = makeTrack(1, { title: null, artist: null, needs_tags: true, file_name: "x.mp3" });

    expect(NewTracksMessage.build([track])).toBe("New from Telegram: x.mp3 · needs a name");
  });

  it("shows just the title when a single track has no artist and needs nothing", () => {
    const track = makeTrack(1, { title: "Song", artist: null });

    expect(NewTracksMessage.build([track])).toBe("New from Telegram: Song");
  });

  it("counts two or more tracks", () => {
    expect(NewTracksMessage.build([makeTrack(1), makeTrack(2), makeTrack(3)])).toBe(
      "3 new tracks from Telegram",
    );
  });
});
