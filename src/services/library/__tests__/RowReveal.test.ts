import { describe, expect, it } from "vitest";

import { TRACK_ROW_HEIGHT } from "../../../constants/trackList";
import { RowReveal } from "../RowReveal";

describe("RowReveal", () => {
  it("puts the row in the middle of the viewport", () => {
    expect(RowReveal.scrollTop(100, 0, 600)).toBe(100 * TRACK_ROW_HEIGHT - 274);
  });

  it("counts the space above the first row", () => {
    expect(RowReveal.scrollTop(100, 80, 600)).toBe(100 * TRACK_ROW_HEIGHT + 80 - 274);
  });

  it("never scrolls above the top", () => {
    expect(RowReveal.scrollTop(1, 0, 600)).toBe(0);
  });
});
