import { describe, expect, it, vi } from "vitest";

import { CONTEXT_MENU_LABELS as LABELS } from "../../../constants/labels";
import { TrackMenuItems } from "../TrackMenuItems";

function handlers() {
  return {
    playNext: vi.fn(),
    enqueue: vi.fn(),
    edit: vi.fn(),
    showInFolder: vi.fn(),
    properties: vi.fn(),
    openArtist: vi.fn(),
    toggleLike: vi.fn(),
    addToPlaylist: vi.fn(),
    removeFromPlaylist: vi.fn(),
  };
}

describe("TrackMenuItems", () => {
  it("lists every item of FR-006-6 for one track, in order", () => {
    const items = TrackMenuItems.build([7], handlers(), "Example", false);

    expect(items.map((item) => item.label)).toEqual([
      LABELS.playNext,
      LABELS.addToQueue,
      LABELS.editTags,
      LABELS.like,
      LABELS.addToPlaylist,
      LABELS.goToArtist,
      LABELS.showInFolder,
      LABELS.properties,
    ]);
  });

  it("enables Add to playlist, which opens the picker and keeps the menu open", () => {
    const given = handlers();
    const item = TrackMenuItems.build([7, 8], given, null, null).find(
      (i) => i.id === "add-to-playlist",
    );

    item?.onSelect();

    expect(item?.disabled).toBeUndefined();
    expect(item?.keepOpen).toBe(true);
    expect(given.addToPlaylist).toHaveBeenCalledTimes(1);
  });

  it("has no Remove from this playlist outside a playlist view", () => {
    const labels = TrackMenuItems.build([7], handlers(), null, false).map((item) => item.label);

    expect(labels).not.toContain(LABELS.removeFromPlaylist);
  });

  it("in a playlist view removes by the track's index among the playlist's present tracks", () => {
    const given = handlers();
    const playlist = { id: 5, trackIds: [30, 20, 10], anchorOccurrence: 0 };
    const items = TrackMenuItems.build([10], given, null, false, playlist);

    items.find((item) => item.label === LABELS.removeFromPlaylist)?.onSelect();

    expect(given.removeFromPlaylist).toHaveBeenCalledWith(5, [2]);
  });

  it("removes several selected tracks, each by its own index", () => {
    const given = handlers();
    const items = TrackMenuItems.build([10, 30], given, null, null, {
      id: 5,
      trackIds: [30, 20, 10],
      anchorOccurrence: 0,
    });

    items.find((item) => item.id === "remove-from-playlist")?.onSelect();

    expect(given.removeFromPlaylist).toHaveBeenCalledWith(5, [0, 2]);
  });

  it("removes the copy the menu was opened on when the playlist holds the track twice", () => {
    const given = handlers();
    const trackIds = [10, 20, 10, 30, 10];
    for (const [anchorOccurrence, expected] of [
      [0, 0],
      [1, 2],
      [2, 4],
    ]) {
      const items = TrackMenuItems.build([10], given, null, false, {
        id: 5,
        trackIds,
        anchorOccurrence,
      });
      items.find((item) => item.id === "remove-from-playlist")?.onSelect();
      expect(given.removeFromPlaylist).toHaveBeenLastCalledWith(5, [expected]);
    }
  });

  it("removes every copy of each selected track when several rows are selected", () => {
    const given = handlers();
    const items = TrackMenuItems.build([10, 10, 30], given, null, null, {
      id: 5,
      trackIds: [10, 20, 10, 30],
      anchorOccurrence: 0,
    });
    items.find((item) => item.id === "remove-from-playlist")?.onSelect();
    expect(given.removeFromPlaylist).toHaveBeenCalledWith(5, [0, 2, 3]);
  });

  it("hands the track to each single-track item", () => {
    const given = handlers();
    for (const item of TrackMenuItems.build([7], given, "Example", false)) {
      item.onSelect();
    }

    expect(given.playNext).toHaveBeenCalledWith([7]);
    expect(given.enqueue).toHaveBeenCalledWith([7]);
    expect(given.edit).toHaveBeenCalledWith(7);
    expect(given.showInFolder).toHaveBeenCalledWith(7);
    expect(given.properties).toHaveBeenCalledWith(7);
    expect(given.openArtist).toHaveBeenCalledWith("Example");
    expect(given.toggleLike).toHaveBeenCalledWith(7);
  });

  it("for several tracks keeps only the items that apply to all of them", () => {
    const given = handlers();
    const items = TrackMenuItems.build([3, 1, 2], given, "Example", null);

    expect(items.map((item) => item.label)).toEqual([
      LABELS.playNext,
      LABELS.addToQueue,
      LABELS.addToPlaylist,
    ]);
    items[0].onSelect();
    items[1].onSelect();
    expect(given.playNext).toHaveBeenCalledWith([3, 1, 2]);
    expect(given.enqueue).toHaveBeenCalledWith([3, 1, 2]);
  });

  it("leaves out Go to artist for a track with no artist", () => {
    const labels = TrackMenuItems.build([7], handlers(), null, false).map((item) => item.label);

    expect(labels).not.toContain(LABELS.goToArtist);
  });

  it("offers Unlike for a liked track, so the keyboard can reach the like", () => {
    const labels = TrackMenuItems.build([7], handlers(), null, true).map((item) => item.label);

    expect(labels).toContain(LABELS.unlike);
    expect(labels).not.toContain(LABELS.like);
  });

  it("has no like item for several tracks", () => {
    const labels = TrackMenuItems.build([1, 2], handlers(), null, null).map((item) => item.label);

    expect(labels).not.toContain(LABELS.like);
    expect(labels).not.toContain(LABELS.unlike);
  });
});
