// Sets the app version everywhere. Usage: node scripts/set-version.mjs <x.y.z> | --check
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { VersionFiles } from "./version/VersionFiles.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const files = new VersionFiles(root);
const [arg] = process.argv.slice(2);

if (arg === "--check") {
  const expected = files.current()[0].version;
  const differing = files.differing(expected);
  if (differing.length > 0) {
    console.error(`Versions differ from ${expected} (package.json): ${differing.join(", ")}`);
    process.exit(1);
  }
  console.log(`All versions are ${expected}`);
} else if (VersionFiles.isValid(arg)) {
  const changed = files.set(arg);
  console.log(changed.length > 0 ? `Set ${arg} in: ${changed.join(", ")}` : `Already ${arg}`);
} else {
  console.error(`Usage: set-version.mjs <x.y.z> | --check (got "${arg ?? ""}")`);
  process.exit(1);
}
