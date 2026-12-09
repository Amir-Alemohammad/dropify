import { describe, expect, it } from "vitest";

import { formatClock } from "../formatClock";

describe("formatClock", () => {
  it("formats minutes and seconds", () => {
    expect(formatClock(0)).toBe("0:00");
    expect(formatClock(83_900)).toBe("1:23");
    expect(formatClock(225_000)).toBe("3:45");
  });

  it("adds hours from one hour up", () => {
    expect(formatClock(3_723_000)).toBe("1:02:03");
  });

  it("treats negative times as zero", () => {
    expect(formatClock(-5)).toBe("0:00");
  });
});
