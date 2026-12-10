import { describe, expect, it } from "vitest";

import { coverGradient } from "../coverGradient";
import { hashHue } from "../hashHue";

describe("coverGradient", () => {
  it("is stable for the same label", () => {
    expect(coverGradient("Sara Vahdat")).toEqual(coverGradient("Sara Vahdat"));
  });

  it("differs for different labels", () => {
    expect(coverGradient("Sara Vahdat")).not.toEqual(coverGradient("Daft Punk"));
  });

  it("matches the prototype formula", () => {
    // "a" = 97, "ab" = 97 * 31 + 98 = 3105 -> 3105 % 360 = 225
    expect(hashHue("a")).toBe(97);
    expect(hashHue("ab")).toBe(225);
    expect(coverGradient("ab")).toEqual({
      from: "hsl(225 55% 48%)",
      to: "hsl(265 60% 32%)",
    });
  });

  it("wraps the second hue past 360", () => {
    expect(hashHue("hello")).toBe(322);
    expect(coverGradient("hello")).toEqual({
      from: "hsl(322 55% 48%)",
      to: "hsl(2 60% 32%)",
    });
  });

  it("stays in range for long input", () => {
    const hue = hashHue("x".repeat(500));
    expect(hue).toBeGreaterThanOrEqual(0);
    expect(hue).toBeLessThan(360);
  });
});
