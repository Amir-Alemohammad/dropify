import { describe, expect, it } from "vitest";

import { formatTotalTime } from "../formatTotalTime";

describe("formatTotalTime", () => {
  it.each([
    [0, "0 s"],
    [30_000, "30 s"],
    [60_000, "1 min"],
    [42 * 60_000 + 59_000, "42 min"],
    [(5 * 60 + 12) * 60_000, "5 h 12 min"],
    [3_600_000, "1 h 0 min"],
  ])("formats %i ms as %s", (ms, text) => {
    expect(formatTotalTime(ms)).toBe(text);
  });
});
