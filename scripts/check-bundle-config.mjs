// Checks the bundle configuration and desktop template. Usage: pnpm check:bundle
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { BundleConfigChecker } from "./bundle/BundleConfigChecker.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const failures = new BundleConfigChecker(join(root, "src-tauri")).run();

if (failures.length > 0) {
  for (const failure of failures) console.error(`FAIL: ${failure}`);
  process.exit(1);
}
console.log("Bundle configuration OK");
