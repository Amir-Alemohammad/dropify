import { describe, expect, it } from "vitest";

import { UiPrefsCodec } from "../UiPrefsCodec";

describe("UiPrefsCodec.encode", () => {
  it("does not save the settings screen as the last view", () => {
    const prefs = UiPrefsCodec.encode({ view: "settings", sorts: {}, scrolls: {} });

    expect(prefs.last_view).toBe("all");
  });
});
