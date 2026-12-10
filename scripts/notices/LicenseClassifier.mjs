const STRONG_COPYLEFT = /GPL|EUPL|SSPL/i;
const FILE_LEVEL_COPYLEFT = /MPL|CDDL|CPL|EPL/i;
const UNKNOWN = new Set(["", "UNKNOWN", "SEE LICENSE IN LICENSE"]);

/** Decides whether a license expression needs a human look before release. */
export class LicenseClassifier {
  /** @param {string | null | undefined} expression SPDX-like expression, as the package manager reports it */
  reasonToReview(expression) {
    const text = (expression ?? "").trim();
    if (UNKNOWN.has(text.toUpperCase())) return "unknown license";
    const alternatives = text.replace(/[()]/g, "").split(/\s+OR\s+|\s*\/\s*/i);
    if (alternatives.every((alternative) => STRONG_COPYLEFT.test(alternative))) {
      return "strong copyleft";
    }
    if (alternatives.every((alternative) => this.#isCopyleft(alternative))) {
      return "file-level copyleft";
    }
    return null;
  }

  #isCopyleft(alternative) {
    return STRONG_COPYLEFT.test(alternative) || FILE_LEVEL_COPYLEFT.test(alternative);
  }
}
