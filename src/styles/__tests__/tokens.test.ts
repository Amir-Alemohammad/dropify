import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

const css = readFileSync(join(__dirname, "..", "tokens.css"), "utf8");

function declarationsOf(selector: string): string[] {
  const start = css.indexOf(`${selector} {`);
  expect(start).toBeGreaterThanOrEqual(0);
  const body = css.slice(css.indexOf("{", start) + 1, css.indexOf("}", start));
  return body
    .split(";")
    .map((line) => line.trim())
    .filter(Boolean);
}

describe("tokens.css", () => {
  it("defines the same declarations for OS dark and forced dark", () => {
    const osDark = declarationsOf(':root:not([data-theme="light"])');
    const forcedDark = declarationsOf(':root[data-theme="dark"]');
    expect(osDark.length).toBeGreaterThan(0);
    expect(osDark).toEqual(forcedDark);
  });

  it("does not redefine the theme-independent cover tokens in dark", () => {
    const forcedDark = declarationsOf(':root[data-theme="dark"]').join("\n");
    expect(forcedDark).not.toContain("--cover-fg");
    expect(forcedDark).not.toContain("--cover-shadow");
  });
});
