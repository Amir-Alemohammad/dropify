import { describe, expect, it } from "vitest";
import { makeTrack } from "../../services/library/__tests__/trackFixture";
import { LibrarySelectors } from "../librarySelectors";

describe("LibrarySelectors.orderedTracks", () => {
  it("returns tracks in display order, skipping ids that are gone", () => {
    const state = { tracksById: { 1: makeTrack(1), 2: makeTrack(2) }, order: [2, 9, 1] };
    expect(LibrarySelectors.orderedTracks(state).map((t) => t.id)).toEqual([2, 1]);
  });
});
