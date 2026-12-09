import { describe, expect, it } from "vitest";
import cases from "../../../../docs/design/normalization-cases.json";
import { TextNormalizer } from "../TextNormalizer";

describe("TextNormalizer shared cases", () => {
  it("has cases", () => {
    expect(cases.length).toBeGreaterThan(0);
  });

  it.each(cases)("$name", ({ input, expected }) => {
    expect(TextNormalizer.normalize(input)).toBe(expected);
  });
});
