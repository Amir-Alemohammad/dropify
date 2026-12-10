import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const IDENT = "[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*";
const NUM = "(?:0|[1-9]\\d*)";
const SEMVER = new RegExp(`^${NUM}\\.${NUM}\\.${NUM}(?:-${IDENT})?(?:\\+${IDENT})?$`);
const PACKAGE_NAME = "dropify";

/** Reads and rewrites the app version in package.json, Cargo.toml, Cargo.lock and tauri.conf.json. */
export class VersionFiles {
  /** @param {string} root repository root */
  constructor(root) {
    this.root = root;
    this.targets = [
      {
        file: "package.json",
        read: (t) => this.#jsonVersion(t),
        write: (t, v) => this.#setJson(t, v),
      },
      {
        file: "src-tauri/tauri.conf.json",
        read: (t) => this.#jsonVersion(t),
        write: (t, v) => this.#setJson(t, v),
      },
      {
        file: "src-tauri/Cargo.toml",
        read: (t) => this.#cargoTomlVersion(t),
        write: (t, v) => this.#setCargoToml(t, v),
      },
      {
        file: "src-tauri/Cargo.lock",
        read: (t) => this.#cargoLockVersion(t),
        write: (t, v) => this.#setCargoLock(t, v),
      },
    ];
  }

  static isValid(version) {
    return SEMVER.test(version ?? "");
  }

  /** @returns {{file: string, version: string}[]} the version found in each file */
  current() {
    return this.targets.map((target) => ({
      file: target.file,
      version: target.read(this.#text(target.file)),
    }));
  }

  /** @returns {string[]} files whose version differs from `expected` */
  differing(expected) {
    return this.current()
      .filter(({ version }) => version !== expected)
      .map(({ file }) => file);
  }

  /** Rewrites every file; returns the files whose content changed. */
  set(version) {
    const changed = [];
    for (const target of this.targets) {
      const before = this.#text(target.file);
      const after = target.write(before, version);
      if (target.read(after) !== version)
        throw new Error(`Could not set the version in ${target.file}`);
      if (after !== before) {
        writeFileSync(join(this.root, target.file), after);
        changed.push(target.file);
      }
    }
    return changed;
  }

  #text(file) {
    return readFileSync(join(this.root, file), "utf8");
  }

  #jsonVersion(text) {
    return JSON.parse(text).version;
  }

  #setJson(text, version) {
    return text.replace(/^( {2}"version":\s*")[^"]*(")/m, `$1${version}$2`);
  }

  #packageSection(text) {
    const start = text.indexOf("[package]");
    const next = text.indexOf("\n[", start + 1);
    return { start, end: next === -1 ? text.length : next };
  }

  #cargoTomlVersion(text) {
    const { start, end } = this.#packageSection(text);
    return /^version\s*=\s*"([^"]*)"/m.exec(text.slice(start, end))?.[1];
  }

  #setCargoToml(text, version) {
    const { start, end } = this.#packageSection(text);
    const section = text.slice(start, end).replace(/^(version\s*=\s*")[^"]*(")/m, `$1${version}$2`);
    return text.slice(0, start) + section + text.slice(end);
  }

  get #lockEntry() {
    return new RegExp(`(\\[\\[package\\]\\]\\nname = "${PACKAGE_NAME}"\\nversion = ")([^"]*)(")`);
  }

  #cargoLockVersion(text) {
    return this.#lockEntry.exec(text)?.[2];
  }

  #setCargoLock(text, version) {
    return text.replace(this.#lockEntry, `$1${version}$3`);
  }
}
