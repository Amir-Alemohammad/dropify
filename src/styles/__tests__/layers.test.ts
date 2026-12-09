import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

const stylesDir = join(__dirname, "..");
const read = (file: string) => readFileSync(join(stylesDir, file), "utf8");
const tokens = read("tokens.css");

/** Every `--z-*` token and its number, from tokens.css. */
function layerTokens(): Map<string, number> {
  const found = tokens.matchAll(/(--z-[a-z-]+):\s*(\d+);/g);
  return new Map(Array.from(found, ([, name, value]) => [name, Number(value)]));
}

/** The declarations of the first rule for `selector` in `css`. */
function ruleBody(css: string, selector: string): string {
  const start = css.indexOf(`${selector} {`);
  expect(start).toBeGreaterThanOrEqual(0);
  return css.slice(css.indexOf("{", start) + 1, css.indexOf("}", start));
}

describe("stacking layers", () => {
  it("puts the modal layer above every other layer token", () => {
    const layers = layerTokens();
    const modal = layers.get("--z-modal");
    expect(modal).toBeDefined();
    const others = Array.from(layers).filter(([name]) => name !== "--z-modal");
    expect(others.length).toBeGreaterThan(0);
    for (const [, value] of others) {
      expect(modal).toBeGreaterThan(value);
    }
  });

  it("raises the dialog backdrop to the modal layer", () => {
    expect(ruleBody(read("dialog.css"), ".dialog-backdrop")).toContain("z-index: var(--z-modal)");
  });

  it("gives every z-index a layer token, so no raw number can climb over the modal", () => {
    const sheets = readdirSync(stylesDir).filter((file) => file.endsWith(".css"));
    for (const sheet of sheets) {
      const raw = read(sheet).match(/z-index:\s*-?\d+/g) ?? [];
      expect({ sheet, raw }).toEqual({ sheet, raw: [] });
    }
  });
});
