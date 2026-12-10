import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { VersionFiles } from "../version/VersionFiles.mjs";

const REPO_ROOT = join(import.meta.dirname, "..", "..");
const COPIED = [
  "package.json",
  "src-tauri/tauri.conf.json",
  "src-tauri/Cargo.toml",
  "src-tauri/Cargo.lock",
];

describe("VersionFiles", () => {
  let root;
  let files;
  let current;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "dropify-version-"));
    mkdirSync(join(root, "src-tauri"));
    for (const file of COPIED) cpSync(join(REPO_ROOT, file), join(root, file));
    files = new VersionFiles(root);
    current = JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version;
  });

  afterEach(() => rmSync(root, { recursive: true, force: true }));

  const read = (file) => readFileSync(join(root, file), "utf8");

  it("sets the version in every file", () => {
    files.set("9.8.7");
    expect(files.current().map((f) => f.version)).toEqual(["9.8.7", "9.8.7", "9.8.7", "9.8.7"]);
    expect(files.differing("9.8.7")).toEqual([]);
  });

  it("leaves dependency versions alone", () => {
    const depLines = (text) => text.split("\n").filter((l) => /^[a-z-]+ = .*version|"=\d/.test(l));
    const toml = depLines(read("src-tauri/Cargo.toml"));
    const lockBefore = read("src-tauri/Cargo.lock");
    files.set("9.8.7");
    expect(depLines(read("src-tauri/Cargo.toml"))).toEqual(toml);
    const changedLines = lockBefore
      .split("\n")
      .filter((line, i) => line !== read("src-tauri/Cargo.lock").split("\n")[i]);
    expect(changedLines).toEqual([`version = "${current}"`]);
    expect(JSON.parse(read("package.json")).dependencies.react).toBe("18.3.1");
  });

  it("rejects bad input", () => {
    for (const bad of ["1.2", "v1.2.3", "", undefined, "1.2.3.4"]) {
      expect(VersionFiles.isValid(bad)).toBe(false);
    }
    expect(VersionFiles.isValid("0.1.1")).toBe(true);
    expect(VersionFiles.isValid("1.0.0-rc.1")).toBe(true);
  });

  it("detects drift", () => {
    writeFileSync(
      join(root, "package.json"),
      read("package.json").replace(`"version": "${current}"`, '"version": "99.0.0"'),
    );
    expect(files.differing(current)).toEqual(["package.json"]);
  });
});
