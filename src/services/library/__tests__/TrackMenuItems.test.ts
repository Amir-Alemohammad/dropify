import { describe, expect, it, vi } from "vitest";

import { CONTEXT_MENU_LABELS as LABELS, TRACK_ROW_LABELS } from "../../../constants/labels";
import { TrackMenuItems } from "../TrackMenuItems";

function handlers() {
  return {
    playNext: vi.fn(),
    enqueue: vi.fn(),
    edit: vi.fn(),
    showInFolder: vi.fn(),
    properties: vi.fn(),
  };
}

describe("TrackMenuItems", () => {
  it("lists every item of FR-006-6 for one track, in order", () => {
    const items = TrackMenuItems.build([7], handlers());

    expect(items.map((item) => item.label)).toEqual([
      LABELS.playNext,
      LABELS.addToQueue,
      LABELS.editTags,
      LABELS.addToPlaylist,
      LABELS.showInFolder,
      LABELS.properties,
    ]);
  });

  it("disables Add to playlist with the playlists tooltip until spec 007", () => {
    const item = TrackMenuItems.build([7], handlers()).find((i) => i.id === "add-to-playlist");

    expect(item?.disabled).toBe(true);
    expect(item?.tooltip).toBe(TRACK_ROW_LABELS.arrivesWithPlaylists);
  });

  it("hands the track to each single-track item", () => {
    const given = handlers();
    for (const item of TrackMenuItems.build([7], given)) {
      item.onSelect();
    }

    expect(given.playNext).toHaveBeenCalledWith([7]);
    expect(given.enqueue).toHaveBeenCalledWith([7]);
    expect(given.edit).toHaveBeenCalledWith(7);
    expect(given.showInFolder).toHaveBeenCalledWith(7);
    expect(given.properties).toHaveBeenCalledWith(7);
  });

  it("for several tracks keeps only the items that apply to all of them", () => {
    const given = handlers();
    const items = TrackMenuItems.build([3, 1, 2], given);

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
});
