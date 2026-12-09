import { describe, expect, it } from "vitest";

import { SortPolicy } from "../SortPolicy";

describe("SortPolicy", () => {
  it("defaults the Liked view to recently liked and the others to recently added", () => {
    expect(SortPolicy.defaultFor("liked")).toBe("liked");
    expect(SortPolicy.defaultFor("all")).toBe("added");
    expect(SortPolicy.defaultFor("artists")).toBe("added");
  });

  it("offers the liked sort only in the Liked view", () => {
    expect(SortPolicy.optionsFor("liked")).toContain("liked");
    expect(SortPolicy.optionsFor("liked")).toContain("title");
    expect(SortPolicy.optionsFor("all")).not.toContain("liked");
  });
});
