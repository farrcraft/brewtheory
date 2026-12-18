/**
 * Setup doctor (ADR-0005 Decision 4: `just setup` verifies toolchains). Checks that the tools the `justfile` needs are
 * installed at the pinned versions, and prints how to install any that are missing. Uses only Node built-ins, so it
 * runs before `pnpm install`.
 *
 * Usage: `node tools/repo-tools/src/doctor.ts` (run by `just setup`). Add `--mobile` to also check the Android
 * toolchain (SDK, the pinned NDK, and the JDK) and, on macOS, the iOS toolchain (Xcode, a simulator runtime, XcodeGen),
 * which only mobile builds need.
 */
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import { checkAndroid } from "./android.ts";
import { checkIos } from "./ios.ts";

/**
 * cargo-deny isn't pinned by any lockfile; this is the version the checks are written against. CI pins the same
 * version, and Renovate updates every copy together.
 */
// renovate: datasource=crate depName=cargo-deny
export const CARGO_DENY_VERSION = "0.22.3";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
const windows = process.platform === "win32";

interface Check {
  tool: string;
  ok: boolean;
  /** `false` makes a failed check a warning rather than an error. */
  required: boolean;
  detail: string;
}

/** Runs a fixed command string and returns its trimmed stdout, or `null` if it can't run. */
function run(command: string): string | null {
  const result = spawnSync(command, { cwd: root, encoding: "utf8", shell: true });
  return result.status === 0 ? result.stdout.trim() : null;
}

/** Compares dotted numeric versions: negative, zero, or positive like a sort comparator. */
export function compareVersions(a: string, b: string): number {
  const left = a.split(".").map(Number);
  const right = b.split(".").map(Number);
  for (let i = 0; i < Math.max(left.length, right.length); i += 1) {
    const difference = (left[i] ?? 0) - (right[i] ?? 0);
    if (difference !== 0) {
      return difference;
    }
  }
  return 0;
}

function checkNode(): Check[] {
  const pinned = readFileSync(path.join(root, ".node-version"), "utf8").trim().replace(/^v/, "");
  const actual = process.versions.node;
  const hint = `install Node ${pinned} (the version in .node-version), e.g. with fnm, nvm, or volta`;
  if (actual === pinned) {
    return [{ tool: "node", ok: true, required: true, detail: actual }];
  }
  const sameMajor = actual.split(".")[0] === pinned.split(".")[0];
  return [{ tool: "node", ok: false, required: !sameMajor, detail: `${actual}, expected ${pinned}: ${hint}` }];
}

function checkPnpm(): Check[] {
  const manifest = JSON.parse(readFileSync(path.join(root, "package.json"), "utf8")) as { packageManager: string };
  const pinned = manifest.packageManager.replace(/^pnpm@/, "").split("+")[0] ?? "";
  const actual = run("pnpm --version");
  const hint = windows
    ? 'run `corepack enable pnpm --install-directory "$env:APPDATA\\npm"` (no admin rights needed)'
    : "run `corepack enable pnpm`";
  if (actual === null) {
    return [{ tool: "pnpm", ok: false, required: true, detail: `not found: ${hint}` }];
  }
  return [
    {
      tool: "pnpm",
      ok: actual === pinned,
      required: true,
      detail: actual === pinned ? actual : `${actual}, expected ${pinned} (packageManager): ${hint}`,
    },
  ];
}

function checkRust(): Check[] {
  const rustup = run("rustup --version");
  if (rustup === null) {
    return [{ tool: "rustup", ok: false, required: true, detail: "not found: install it from https://rustup.rs" }];
  }
  const deny = run("cargo deny --version");
  const denyVersion = deny?.replace(/^cargo-deny\s+/, "") ?? null;
  const denyHint = `run \`cargo install --locked cargo-deny@${CARGO_DENY_VERSION}\``;
  return [
    { tool: "rustup", ok: true, required: true, detail: rustup.split("\n")[0] ?? rustup },
    denyVersion === null
      ? { tool: "cargo-deny", ok: false, required: true, detail: `not found: ${denyHint}` }
      : {
          tool: "cargo-deny",
          ok: compareVersions(denyVersion, CARGO_DENY_VERSION) >= 0,
          required: true,
          detail:
            compareVersions(denyVersion, CARGO_DENY_VERSION) >= 0
              ? denyVersion
              : `${denyVersion}, expected ${CARGO_DENY_VERSION} or later: ${denyHint}`,
        },
  ];
}

function main(): void {
  const mobile = process.argv.includes("--mobile");
  const mobileChecks = mobile ? [...checkAndroid(), ...(process.platform === "darwin" ? checkIos() : [])] : [];
  const checks = [...checkNode(), ...checkPnpm(), ...checkRust(), ...mobileChecks];
  for (const check of checks) {
    const mark = check.ok ? "ok  " : check.required ? "FAIL" : "warn";
    console.log(`${mark} ${check.tool.padEnd(10)} ${check.detail}`);
  }
  if (checks.some((check) => !check.ok && check.required)) {
    console.error("\nsetup: install the missing tools above, then run `just setup` again.");
    process.exitCode = 1;
  }
}

if (process.argv[1] !== undefined && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main();
}
