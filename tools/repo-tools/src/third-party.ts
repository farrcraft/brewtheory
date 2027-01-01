/**
 * The names, versions, and license texts of all third-party software in the app (SPEC-0002 R-5): crates, npm packages, and
 * fonts. The UI build calls `collectThirdParty` (vite.config.ts), so the About screen's list always matches the lockfiles.
 * It is one list for all systems, although a few crates are in the app only on some.
 *
 * Usage: `node tools/repo-tools/src/third-party.ts` only checks that the list is complete (run by `just deps`).
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import { installedPackages } from "./js-licenses.ts";
import { cargoMetadata, shippedCrates } from "./third-party/crates.ts";
import { thirdParty, type Config, type Shipped } from "./third-party/texts.ts";
import type { ThirdParty } from "./third-party/types.ts";

/** The app's crate and its npm package have the same name. */
const APP = "brewtheory";

/** What the UI's bundle can contain: the app's npm dependencies, and theirs. */
function shippedNpmPackages(root: string): Shipped[] {
  return installedPackages(root, `--filter ${APP}`, "--prod").flatMap(({ name, versions, license, paths }) =>
    versions.map((version, index) => ({
      name,
      version,
      license,
      repository: null,
      source: `https://www.npmjs.com/package/${name}/v/${version}`,
      // pnpm lists one folder for each version.
      folder: paths[index] ?? "",
    })),
  );
}

export function collectThirdParty(root: string): ThirdParty {
  const config = JSON.parse(readFileSync(path.join(root, "tools/repo-tools/third-party.json"), "utf8")) as Config;
  const crates = shippedCrates(cargoMetadata(root, config.targets), APP);
  return thirdParty([...crates, ...shippedNpmPackages(root)], config, root);
}

function main(): void {
  const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
  try {
    const { packages, texts } = collectThirdParty(root);
    const size = Math.round(texts.join("").length / 1024);
    console.log(
      `third-party licenses: ok (${String(packages.length)} packages, ${String(texts.length)} texts, ${String(size)} KB)`,
    );
  } catch (error) {
    console.error(`error: ${error instanceof Error ? error.message : String(error)}`);
    process.exitCode = 1;
  }
}

if (process.argv[1] !== undefined && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main();
}
