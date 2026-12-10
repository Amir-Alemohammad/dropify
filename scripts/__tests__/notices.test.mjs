import { describe, expect, it } from "vitest";
import { LicenseClassifier } from "../notices/LicenseClassifier.mjs";
import { NoticesRenderer } from "../notices/NoticesRenderer.mjs";

describe("LicenseClassifier", () => {
  const classifier = new LicenseClassifier();

  it("accepts permissive licenses and dual licenses with a permissive option", () => {
    expect(classifier.reasonToReview("MIT")).toBeNull();
    expect(classifier.reasonToReview("MIT OR Apache-2.0")).toBeNull();
    expect(classifier.reasonToReview("MIT OR LGPL-3.0")).toBeNull();
    expect(classifier.reasonToReview("Apache-2.0/MIT")).toBeNull();
  });

  it("flags unknown and copyleft licenses", () => {
    expect(classifier.reasonToReview(null)).toBe("unknown license");
    expect(classifier.reasonToReview("UNKNOWN")).toBe("unknown license");
    expect(classifier.reasonToReview("GPL-3.0-only")).toBe("strong copyleft");
    expect(classifier.reasonToReview("LGPL-2.1 OR GPL-3.0")).toBe("strong copyleft");
    expect(classifier.reasonToReview("MPL-2.0")).toBe("file-level copyleft");
  });
});

describe("NoticesRenderer", () => {
  const sources = {
    rust: [
      { name: "serde", version: "1.0.0", license: "MIT OR Apache-2.0", repository: "https://x" },
    ],
    javascript: [{ name: "left-pad", version: "2.0.0", license: "GPL-3.0", repository: null }],
    fonts: [{ family: "Vazirmatn", copyright: "Copyright 2015 Vazirmatn", text: "OFL text" }],
  };

  it("lists libraries, fonts and the review section", () => {
    const text = new NoticesRenderer().render(sources);
    expect(text).toContain("## Needs review");
    expect(text).toContain("- left-pad 2.0.0: GPL-3.0 (strong copyleft)");
    expect(text).toContain("| serde | 1.0.0 | MIT OR Apache-2.0 | https://x |");
    expect(text).toContain("| Vazirmatn | SIL Open Font License 1.1 |");
    expect(text).toContain("OFL text");
  });

  it("says nothing is flagged when every license is fine", () => {
    const text = new NoticesRenderer().render({ ...sources, javascript: [] });
    expect(text).toContain("Nothing flagged");
  });
});
