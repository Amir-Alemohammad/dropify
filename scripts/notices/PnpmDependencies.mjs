import { execFileSync } from "node:child_process";

/** JavaScript libraries the UI bundle ships: the production dependencies pnpm reports. */
export class PnpmDependencies {
  /** @param {string} root repository root */
  constructor(root) {
    this.root = root;
  }

  /** @returns {{name: string, version: string, license: string | null, repository: string | null}[]} */
  list() {
    const output = execFileSync("pnpm", ["licenses", "list", "--json", "--prod"], {
      cwd: this.root,
      encoding: "utf8",
      maxBuffer: 64 * 1024 * 1024,
    });
    const entries = Object.values(JSON.parse(output)).flat();
    return entries
      .flatMap((entry) =>
        entry.versions.map((version) => ({
          name: entry.name,
          version,
          license: entry.license ?? null,
          repository: entry.homepage ?? null,
        })),
      )
      .sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
  }
}
