import { readFileSync } from "node:fs";
import { join } from "node:path";

const FONTS = [
  { family: "Bricolage Grotesque", file: "OFL-BricolageGrotesque.txt" },
  { family: "Vazirmatn", file: "OFL-Vazirmatn.txt" },
  { family: "JetBrains Mono", file: "OFL-JetBrainsMono.txt" },
];

/** The bundled fonts and their SIL Open Font License 1.1 texts (src/assets/fonts/OFL-*.txt). */
export class FontNotices {
  /** @param {string} root repository root */
  constructor(root) {
    this.folder = join(root, "src", "assets", "fonts");
  }

  /** @returns {{family: string, copyright: string, text: string}[]} */
  list() {
    return FONTS.map(({ family, file }) => {
      const text = readFileSync(join(this.folder, file), "utf8").trim();
      return { family, copyright: text.split("\n")[0], text };
    });
  }
}
