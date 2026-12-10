import { describe, expect, it } from "vitest";

import { initials } from "../initials";

describe("initials", () => {
  it("takes the first letters of the first two words", () => {
    expect(initials("Sara Vahdat")).toBe("SV");
    expect(initials("one two three")).toBe("OT");
  });

  it("uses one letter for a single word, digits included", () => {
    expect(initials("044K")).toBe("0");
    expect(initials("madonna")).toBe("M");
  });

  it("ignores punctuation", () => {
    expect(initials("  -- Daft_Punk! ")).toBe("DP");
    expect(initials("AC/DC Live")).toBe("AD");
  });

  it("gives the first letters of Persian input", () => {
    expect(initials("سارا وحدت")).toBe("سو");
  });

  it("keeps a word joined by ZWNJ or ZWJ as one word", () => {
    expect(initials("دل\u200cتنگی")).toBe("د");
    expect(initials("دل\u200cتنگی عشق")).toBe("دع");
    expect(initials("a\u200db c")).toBe("AC");
  });

  it("keeps combining marks inside the word", () => {
    expect(initials("e\u0301cole nord")).toBe("EN");
  });

  it("returns ? for empty or symbol-only input", () => {
    expect(initials("")).toBe("?");
    expect(initials("  !!! ")).toBe("?");
  });
});
