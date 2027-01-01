/**
 * The launch smoke of the `mobile` workflow (PLAN-0002 T6, PC-8): install a debug build on a running Android emulator
 * or iOS simulator, launch it, wait for the UI, check that the app is still running, and save a screenshot and logs.
 * It checks that the app starts, not how it behaves. The UI checks are SPEC-0002 AC-34's.
 *
 * "The UI loaded" means the UI has called the `app_info` command and Rust has answered:
 * - Android: the UI hierarchy (`uiautomator dump`, which includes the WebView's accessibility tree) shows home's
 *   About button, which the UI renders once its startup commands have answered, and no message that one of them failed;
 * - iOS: the unified log has the line that a debug build prints to stdout when it serves `app_info`
 *   (`UI_READY_MARKER` in the app crate). Tauri's iOS entry point forwards stdout to the unified log, so `simctl
 *   launch --stdout` sees nothing. WKWebView exposes neither its console nor its accessibility tree to a command-line
 *   tool.
 *
 * Every artifact (screenshot, UI dump, logs) is written to `--out`, also when a check fails. Uses only Node built-ins.
 *
 * Usage:
 *   node tools/repo-tools/src/mobile-smoke.ts android --apk <path> --out <dir>
 *   node tools/repo-tools/src/mobile-smoke.ts ios --app <path> --device <simulator name> --out <dir>
 */
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import process from "node:process";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { sdkLocation } from "./android.ts";

export const APP_ID = "com.farrcraft.brewtheory";
/** Must match `UI_READY_MARKER` in `apps/brewtheory/src-tauri/src/app_info.rs`. */
export const UI_READY_MARKER = "brewtheory: ui-ready";
/** How long the UI may take to appear. A just-booted iOS simulator showed a blank page for about 9 s (T5). */
const READY_TIMEOUT_MS = 180_000;
const POLL_MS = 2_000;
/** How long the app must keep running after the UI appears. */
const SETTLE_MS = 10_000;

/** Whether a `uiautomator dump` shows home, and none of the "Couldn't load …" messages of `src/session/startup.ts`. */
export function androidUiReady(dump: string): boolean {
  return dump.includes('text="About"') && !/text="Couldn(?:'|&apos;|&#39;)t load /.test(dump);
}

/** The process id in `adb shell pidof` output, or `null` if the app isn't running. */
export function parsePidof(output: string): number | null {
  const pid = Number(output.trim().split(/\s+/)[0]);
  return Number.isInteger(pid) && pid > 0 ? pid : null;
}

/** The process id in `xcrun simctl launch` output ("com.example.app: 1234"), or `null`. */
export function parseSimctlLaunch(output: string): number | null {
  const match = /^\S+: (\d+)\s*$/m.exec(output);
  return match?.[1] === undefined ? null : Number(match[1]);
}

/**
 * Whether `log show` output has the app's ready line. The first line of the output repeats the predicate, which names
 * the marker too, so only log entries count.
 */
export function iosLogReady(logShowOutput: string): boolean {
  return logShowOutput
    .split("\n")
    .some((line) => line.includes(UI_READY_MARKER) && !line.startsWith("Filtering the log data"));
}

/** A local time in the form `log show --start` takes ("2026-12-20 22:47:59"). */
export function logShowTime(date: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  const day = `${String(date.getFullYear())}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
  return `${day} ${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`;
}

interface SimDevice {
  name: string;
  udid: string;
  isAvailable: boolean;
}

/**
 * The UDID of the available simulator named `name` in `xcrun simctl list devices available --json` output, on the
 * newest iOS runtime that has one, or `null`.
 */
export function findSimulator(listJson: string, name: string): string | null {
  const { devices } = JSON.parse(listJson) as { devices: Record<string, SimDevice[]> };
  const runtimeVersion = (runtime: string): number[] =>
    (/SimRuntime\.iOS-([\d-]+)$/.exec(runtime)?.[1] ?? "").split("-").map(Number);
  const newestFirst = (a: string, b: string): number => {
    const [va, vb] = [runtimeVersion(a), runtimeVersion(b)];
    for (let i = 0; i < Math.max(va.length, vb.length); i++) {
      const diff = (vb[i] ?? 0) - (va[i] ?? 0);
      if (diff !== 0) return diff;
    }
    return 0;
  };
  const runtimes = Object.keys(devices)
    .filter((runtime) => runtime.includes("SimRuntime.iOS-"))
    .sort(newestFirst);
  for (const runtime of runtimes) {
    const device = devices[runtime]?.find((d) => d.name === name && d.isAvailable);
    if (device !== undefined) return device.udid;
  }
  return null;
}

/** Runs a command without a shell. Throws if it fails, unless `check` is false. */
export function run(
  command: string,
  args: string[],
  check = true,
): { status: number | null; stdout: string; stderr: string } {
  const result = spawnSync(command, args, { encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });
  const stdout = result.stdout;
  const stderr = result.stderr;
  if (check && result.status !== 0) {
    throw new Error(
      `${command} ${args.join(" ")} failed (${String(result.status)}): ${stderr.trim() || stdout.trim()}`,
    );
  }
  return { status: result.status, stdout, stderr };
}

/** Runs a command and writes its raw stdout to a file (screenshots are binary). */
function runToFile(command: string, args: string[], file: string): void {
  const result = spawnSync(command, args, { maxBuffer: 256 * 1024 * 1024 });
  writeFileSync(file, result.stdout);
}

async function waitFor(what: string, ready: () => boolean): Promise<void> {
  const deadline = Date.now() + READY_TIMEOUT_MS;
  while (!ready()) {
    if (Date.now() > deadline) {
      throw new Error(`timed out after ${String(READY_TIMEOUT_MS / 1000)} s waiting for ${what}`);
    }
    await sleep(POLL_MS);
  }
}

async function android(apk: string, out: string): Promise<void> {
  const adb = path.join(sdkLocation(process.env, process.platform, os.homedir()), "platform-tools", "adb");
  const shell = (...args: string[]) => run(adb, ["shell", ...args]).stdout;
  try {
    run(adb, ["install", "-r", apk]);
    run(adb, ["logcat", "-c"]);
    const start = shell("am", "start", "-W", "-n", `${APP_ID}/.MainActivity`);
    writeFileSync(path.join(out, "am-start.txt"), start);
    console.log(start.trim());

    let dump = "";
    await waitFor("the UI (home's About button in the UI hierarchy)", () => {
      dump = run(adb, ["exec-out", "uiautomator", "dump", "/dev/tty"], false).stdout;
      return androidUiReady(dump);
    });
    writeFileSync(path.join(out, "android-ui.xml"), dump);
    const pid = parsePidof(run(adb, ["shell", "pidof", APP_ID], false).stdout);
    console.log(`UI loaded; app pid ${String(pid)}`);

    await sleep(SETTLE_MS);
    const after = parsePidof(run(adb, ["shell", "pidof", APP_ID], false).stdout);
    if (after === null || after !== pid) {
      throw new Error(
        `the app is no longer running ${String(SETTLE_MS / 1000)} s after its UI loaded (pid ${String(pid)} → ${String(after)})`,
      );
    }
    console.log(`still running after ${String(SETTLE_MS / 1000)} s`);
  } finally {
    runToFile(adb, ["exec-out", "screencap", "-p"], path.join(out, "android.png"));
    writeFileSync(path.join(out, "logcat.txt"), run(adb, ["logcat", "-d"], false).stdout);
  }
}

async function ios(app: string, deviceName: string, out: string): Promise<void> {
  const list = run("xcrun", ["simctl", "list", "devices", "available", "--json"]).stdout;
  const udid = findSimulator(list, deviceName);
  if (udid === null) {
    const names = [...new Set([...list.matchAll(/"name" : "([^"]+)"/g)].map((m) => m[1]))].join(", ");
    throw new Error(`no available simulator named "${deviceName}". Available: ${names}`);
  }
  // A second early, so the launch's own log lines are inside the window; nothing from an earlier launch is.
  const start = logShowTime(new Date(Date.now() - 1_000));
  const logShow = (predicate: string) =>
    run(
      "xcrun",
      ["simctl", "spawn", udid, "log", "show", "--start", start, "--style", "compact", "--predicate", predicate],
      false,
    ).stdout;
  try {
    run("xcrun", ["simctl", "bootstatus", udid, "-b"]);
    run("xcrun", ["simctl", "install", udid, app]);
    const launch = run("xcrun", ["simctl", "launch", "--terminate-running-process", udid, APP_ID]).stdout;
    const pid = parseSimctlLaunch(launch);
    if (pid === null) throw new Error(`simctl launch printed no process id: ${launch}`);
    console.log(`launched; app pid ${String(pid)}`);

    await waitFor(`"${UI_READY_MARKER}" in the app's log`, () =>
      iosLogReady(logShow(`process == "BrewTheory" AND eventMessage CONTAINS "${UI_READY_MARKER}"`)),
    );
    console.log("UI loaded");

    // Simulator apps are host processes, so signal 0 tells whether the pid is still alive.
    await sleep(SETTLE_MS);
    try {
      process.kill(pid, 0);
    } catch {
      throw new Error(
        `the app is no longer running ${String(SETTLE_MS / 1000)} s after its UI loaded (pid ${String(pid)})`,
      );
    }
    console.log(`still running after ${String(SETTLE_MS / 1000)} s`);
  } finally {
    run("xcrun", ["simctl", "io", udid, "screenshot", path.join(out, "ios.png")], false);
    writeFileSync(path.join(out, "ios-system.log"), logShow('process == "BrewTheory"'));
  }
}

async function main(argv: string[]): Promise<void> {
  const { positionals, values } = parseArgs({
    args: argv,
    allowPositionals: true,
    options: { apk: { type: "string" }, app: { type: "string" }, device: { type: "string" }, out: { type: "string" } },
  });
  const [platform] = positionals;
  const out = path.resolve(values.out ?? "mobile-smoke");
  mkdirSync(out, { recursive: true });
  if (platform === "android" && values.apk !== undefined) {
    await android(path.resolve(values.apk), out);
  } else if (platform === "ios" && values.app !== undefined && values.device !== undefined) {
    await ios(path.resolve(values.app), values.device, out);
  } else {
    throw new Error(
      "usage: mobile-smoke.ts android --apk <path> --out <dir> | ios --app <path> --device <name> --out <dir>",
    );
  }
  console.log(`mobile-smoke: passed; artifacts in ${out}`);
}

if (process.argv[1] !== undefined && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).catch((error: unknown) => {
    console.error(`mobile-smoke: ${error instanceof Error ? error.message : String(error)}`);
    process.exitCode = 1;
  });
}
