import { describe, expect, it } from "vitest";

import { formatBytes } from "../formatBytes";

describe("formatBytes", () => {
  it.each([
    [0, "0 B"],
    [999, "999 B"],
    [1536, "1.5 KB"],
    [5_242_880, "5.0 MB"],
    [3 * 1024 ** 3, "3.0 GB"],
  ])("%d is %s", (bytes, text) => {
    expect(formatBytes(bytes)).toBe(text);
  });
});
