/**
 * iOS toolchain checks and the iOS build wrapper (PLAN-0002 T5). iOS builds need macOS and Xcode, so on any other
 * platform the wrapper says so and exits non-zero. On macOS it checks the toolchain, then runs Tauri's iOS build.
 *
 * The build is an unsigned simulator app for Apple silicon (`just build-ios` passes `--debug --target aarch64-sim
 * --no-sign`). The Rust iOS targets come from `rust-toolchain.toml`. Tauri's CLI installs XcodeGen and libimobiledevice
 * with Homebrew the first time it needs them, so they are warnings here, not errors. Uses only Node built-ins.
 *
 * Usage: `node tools/repo-tools/src/ios.ts <tauri ios args>` (run by `just build-ios`).
 */
import { spawnSync } from "node:child_process";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");

export interface IosCheck {
  tool: string;
  ok: boolean;
  /** `false` makes a failed check a warning rather than an error. */
  required: boolean;
  detail: string;
}

/** The message for a platform that can't build iOS, or `null` on macOS. */
export function unsupportedPlatform(platform: NodeJS.Platform): string | null {
  return platform === "darwin" ? null : `iOS builds need macOS with Xcode; this machine is ${platform}`;
}

/** The Xcode version in `xcodebuild -version` output ("Xcode 27.2\nBuild version 27B52" → "27.2"), or `null`. */
export function xcodeVersion(output: string): string | null {
  return /^Xcode (\d+(?:\.\d+)*)/m.exec(output)?.[1] ?? null;
}

/** The iOS simulator runtime versions in `xcrun simctl list runtimes` output, without duplicates, e.g. `["27.2"]`. */
export function iosRuntimes(output: string): string[] {
  const versions = [...output.matchAll(/^iOS (\d+(?:\.\d+)*) .*SimRuntime\.iOS-/gm)].flatMap((match) =>
    match[1] === undefined ? [] : [match[1]],
  );
  return [...new Set(versions)];
}

/** Runs a fixed command string and returns its trimmed stdout, or `null` if it can't run. */
function run(command: string): string | null {
  const result = spawnSync(command, { cwd: root, encoding: "utf8", shell: true });
  return result.status === 0 ? result.stdout.trim() : null;
}

/** The checks behind `doctor.ts --mobile` (on macOS) and `just build-ios`. */
export function checkIos(): IosCheck[] {
  const xcode = run("xcodebuild -version");
  const version = xcode === null ? null : xcodeVersion(xcode);
  if (version === null) {
    return [
      {
        tool: "xcode",
        ok: false,
        required: true,
        detail: "not found: install Xcode from the App Store, then run `sudo xcode-select -s /Applications/Xcode.app`",
      },
    ];
  }
  const runtimes = iosRuntimes(run("xcrun simctl list runtimes") ?? "");
  const xcodegen = run("xcodegen --version");
  return [
    { tool: "xcode", ok: true, required: true, detail: version },
    {
      tool: "ios-simulator",
      ok: runtimes.length > 0,
      required: false,
      detail:
        runtimes.length > 0
          ? `iOS ${runtimes.join(", ")}`
          : "no iOS simulator runtime: the build works, but to run it install one (`xcodebuild -downloadPlatform iOS`)",
    },
    {
      tool: "xcodegen",
      ok: xcodegen !== null,
      required: false,
      detail: xcodegen ?? "not found: Tauri installs it with Homebrew on first use (or `brew install xcodegen`)",
    },
  ];
}

function main(args: string[]): void {
  const unsupported = unsupportedPlatform(process.platform);
  if (unsupported !== null) {
    console.error(`build-ios: ${unsupported}. Run it on a Mac; CI builds iOS in the \`mobile\` workflow.`);
    process.exitCode = 1;
    return;
  }
  const failed = checkIos().filter((check) => !check.ok && check.required);
  for (const check of failed) {
    console.error(`FAIL ${check.tool.padEnd(10)} ${check.detail}`);
  }
  if (failed.length > 0) {
    console.error("\nios: fix the toolchain above (see the README), then run the command again.");
    process.exitCode = 1;
    return;
  }
  // One command string through the shell, as in android.ts. The arguments are the developer's own, passed through
  // from `just build-ios`.
  const command = ["pnpm", "--filter", "brewtheory", "tauri", "ios", ...args].join(" ");
  const result = spawnSync(command, { cwd: root, shell: true, stdio: "inherit" });
  process.exitCode = result.status ?? 1;
}

if (process.argv[1] !== undefined && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2));
}
