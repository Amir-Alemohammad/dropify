import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const EXPECTED_TARGETS = ["deb", "appimage"];
const EXPECTED_DEPENDS = ["libwebkit2gtk-4.1-0", "libayatana-appindicator3-1", "libasound2t64"];
const EXPECTED_MIME =
  "audio/mpeg;audio/mp4;audio/x-m4a;audio/flac;audio/ogg;audio/x-vorbis+ogg;audio/wav;audio/x-wav;";
const EXPECTED_CATEGORIES = "AudioVideo;Audio;Player;";
const EXPECTED_DOC_FILES = {
  "/usr/share/doc/dropify/THIRD_PARTY_NOTICES.md": "../THIRD_PARTY_NOTICES.md",
  "/usr/share/doc/dropify/LICENSE": "../LICENSE",
};
const PNG_SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

/** Validates the Tauri bundle configuration and desktop entry template (spec 010, AC-010-1). */
export class BundleConfigChecker {
  /** @param {string} tauriDir path to `src-tauri` */
  constructor(tauriDir) {
    this.tauriDir = tauriDir;
    this.failures = [];
  }

  /** @returns {string[]} one message per failed check; empty when everything passes */
  run() {
    const bundle = this.#readConfig().bundle ?? {};
    this.#checkTargets(bundle);
    this.#checkDepends(bundle);
    this.#checkDesktopTemplate(bundle);
    this.#checkDocFiles(bundle);
    this.#checkIcons(bundle);
    return this.failures;
  }

  #readConfig() {
    return JSON.parse(readFileSync(join(this.tauriDir, "tauri.conf.json"), "utf8"));
  }

  #fail(message) {
    this.failures.push(message);
  }

  #checkTargets(bundle) {
    if (JSON.stringify(bundle.targets) !== JSON.stringify(EXPECTED_TARGETS)) {
      this.#fail(`bundle.targets must be ${JSON.stringify(EXPECTED_TARGETS)}`);
    }
  }

  #checkDepends(bundle) {
    const depends = bundle.linux?.deb?.depends ?? [];
    for (const name of EXPECTED_DEPENDS) {
      if (!depends.includes(name)) this.#fail(`bundle.linux.deb.depends is missing ${name}`);
    }
    for (const name of depends) {
      if (/gstreamer/i.test(name)) this.#fail(`bundle.linux.deb.depends must not list ${name}`);
      if (!EXPECTED_DEPENDS.includes(name))
        this.#fail(`bundle.linux.deb.depends has unexpected ${name}`);
    }
  }

  #checkDocFiles(bundle) {
    const files = bundle.linux?.deb?.files ?? {};
    for (const [target, source] of Object.entries(EXPECTED_DOC_FILES)) {
      if (files[target] !== source)
        this.#fail(`bundle.linux.deb.files must map ${target} to ${source}`);
      else if (!existsSync(join(this.tauriDir, source))) this.#fail(`${source} does not exist`);
    }
  }

  #checkDesktopTemplate(bundle) {
    const relative = bundle.linux?.deb?.desktopTemplate;
    const path = relative && join(this.tauriDir, relative);
    if (!path || !existsSync(path)) {
      this.#fail("bundle.linux.deb.desktopTemplate must point to an existing file");
      return;
    }
    const lines = readFileSync(path, "utf8").split("\n");
    const has = (line) => lines.includes(line);
    if (!has("Name=Dropify")) this.#fail("desktop template needs Name=Dropify");
    if (!lines.some((l) => /^Exec=dropify .*%F/.test(l)))
      this.#fail("desktop template needs Exec=dropify with %F");
    if (!has("Icon=dropify")) this.#fail("desktop template needs Icon=dropify");
    if (!has(`MimeType=${EXPECTED_MIME}`))
      this.#fail("desktop template MimeType list differs from the spec");
    if (!has(`Categories=${EXPECTED_CATEGORIES}`))
      this.#fail("desktop template needs the Categories value");
    if (!lines.some((l) => /^StartupWMClass=\S+/.test(l)))
      this.#fail("desktop template needs StartupWMClass");
  }

  #checkIcons(bundle) {
    for (const icon of bundle.icon ?? []) {
      const path = join(this.tauriDir, icon);
      if (!existsSync(path)) {
        this.#fail(`icon ${icon} does not exist`);
        continue;
      }
      this.#checkIconSize(icon, readFileSync(path));
    }
  }

  #checkIconSize(icon, data) {
    const match = /(\d+)x(\d+)(@2x)?\.png$/.exec(icon);
    if (!match) return;
    if (!data.subarray(0, 8).equals(PNG_SIGNATURE)) {
      this.#fail(`icon ${icon} is not a PNG`);
      return;
    }
    const scale = match[3] ? 2 : 1;
    const expected = [Number(match[1]) * scale, Number(match[2]) * scale];
    const actual = [data.readUInt32BE(16), data.readUInt32BE(20)];
    if (expected.join("x") !== actual.join("x")) {
      this.#fail(`icon ${icon} is ${actual.join("x")}, its name says ${expected.join("x")}`);
    }
  }
}
