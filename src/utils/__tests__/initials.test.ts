import { describe, expect, it } from "vitest";

import { initials } from "../initials";

describe("initials", () => {
  it("takes the first letters of the first two words", () => {
    expect(initials("Example")).toBe("AT");
    expect(initials("one two three")).toBe("OT");
  });

  it("uses one letter for a single word, digits included", () => {
    expect(initials("Example")).toBe("0");
    expect(initials("madonna")).toBe("M");
  });

  it("ignores punctuation", () => {
    expect(initials("  -- Daft_Punk! ")).toBe("DP");
    expect(initials("AC/DC Live")).toBe("AD");
  });

  it("gives the first letters of Persian input", () => {
    expect(initials("Example")).toBe("ات");
  });

  it("returns ? for empty or symbol-only input", () => {
    expect(initials("")).toBe("?");
    expect(initials("  !!! ")).toBe("?");
  });
});
