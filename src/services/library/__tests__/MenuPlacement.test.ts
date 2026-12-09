import { describe, expect, it } from "vitest";

import { MenuPlacement } from "../MenuPlacement";

const MENU = { width: 200, height: 300 };
const VIEWPORT = { width: 1000, height: 700 };

describe("MenuPlacement", () => {
  it("keeps a menu that fits where it was opened", () => {
    expect(MenuPlacement.clamp(100, 100, MENU, VIEWPORT)).toEqual({ left: 100, top: 100 });
  });

  it("pulls a menu back from the right and bottom edges", () => {
    expect(MenuPlacement.clamp(950, 650, MENU, VIEWPORT)).toEqual({ left: 792, top: 392 });
  });

  it("never leaves the top-left corner", () => {
    expect(MenuPlacement.clamp(-20, 2, MENU, VIEWPORT)).toEqual({ left: 8, top: 8 });
  });

  it("pins a menu taller than the window to the top margin", () => {
    expect(MenuPlacement.clamp(10, 10, { width: 100, height: 900 }, VIEWPORT).top).toBe(8);
  });
});
