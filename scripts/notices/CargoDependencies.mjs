import { execFileSync } from "node:child_process";
import { join } from "node:path";

const LINUX_TARGET = "x86_64-unknown-linux-gnu";

/** Rust libraries compiled into the app: normal dependencies reachable from the `dropify` package. */
export class CargoDependencies {
  /** @param {string} root repository root */
  constructor(root) {
    this.manifest = join(root, "src-tauri", "Cargo.toml");
  }

  /** @returns {{name: string, version: string, license: string | null, repository: string | null}[]} */
  list() {
    const metadata = this.#metadata();
    const packages = new Map(metadata.packages.map((pkg) => [pkg.id, pkg]));
    const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
    return [...this.#reachable(metadata.resolve.root, nodes)]
      .filter((id) => id !== metadata.resolve.root)
      .map((id) => this.#entry(packages.get(id)))
      .sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
  }

  #metadata() {
    const output = execFileSync(
      "cargo",
      [
        "metadata",
        "--format-version",
        "1",
        "--offline",
        "--filter-platform",
        LINUX_TARGET,
        "--manifest-path",
        this.manifest,
      ],
      { encoding: "utf8", maxBuffer: 256 * 1024 * 1024 },
    );
    return JSON.parse(output);
  }

  #reachable(rootId, nodes) {
    const seen = new Set();
    const pending = [rootId];
    while (pending.length > 0) {
      const id = pending.pop();
      if (seen.has(id)) continue;
      seen.add(id);
      for (const dep of nodes.get(id).deps) {
        if (dep.dep_kinds.some((kind) => kind.kind === null)) pending.push(dep.pkg);
      }
    }
    return seen;
  }

  #entry(pkg) {
    return {
      name: pkg.name,
      version: pkg.version,
      license: pkg.license ?? null,
      repository: pkg.repository ?? null,
    };
  }
}
