/**
 * Repeatable measurements for PLAN-0002 T7 (PC-9), written so the mobile performance-budget ADR's CI check can reuse
 * them. Each timing runs `--runs` times (default 3) and prints every run and the median.
 *
 * - `bundle`: the size of the UI's initial chunk, raw and gzip (level 9): the scripts, module preloads, and
 *   stylesheets that `index.html` loads, after `pnpm --filter brewtheory build`.
 * - `android-start`: cold start on a running emulator or device with the app installed. Each run force-stops the app
 *   (with `--clear`, also clears its data, so every run is a first launch), then launches it with `am start -W`. It
 *   records `am start`'s TotalTime (the first frame) and "interactive": from the launch to the `UI_READY_MARKER` line
 *   that a debug build prints when the UI calls `app_info`, which Android forwards to logcat.
 * - `ios-start`: the same on a booted simulator with the app installed (with `--clear`, it reinstalls `--app` before
 *   each run). "Interactive" runs from just before `simctl launch` to the marker's timestamp in the unified log.
 * - `dev-start`: `just dev-app`'s time from the command to the marker on stdout, which includes any Rust rebuild.
 *
 * Usage:
 *   node tools/repo-tools/src/measure.ts bundle [--dist apps/brewtheory/dist]
 *   node tools/repo-tools/src/measure.ts android-start [--runs 3] [--clear]
 *   node tools/repo-tools/src/measure.ts ios-start --device <simulator name> [--app <path>] [--runs 3] [--clear]
 *   node tools/repo-tools/src/measure.ts dev-start [--runs 3]
 */
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import process from "node:process";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { gzipSync } from "node:zlib";
import { sdkLocation } from "./android.ts";
import { APP_ID, UI_READY_MARKER, findSimulator, logShowTime, run } from "./mobile-smoke.ts";

const TIMEOUT_MS = 180_000;
/** How long the app runs after the marker before the next run stops it, so it isn't stopped mid-startup work. */
const SETTLE_MS = 3_000;

export function median(values: number[]): number {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  if (sorted.length === 0) return Number.NaN;
  return sorted.length % 2 === 1 ? (sorted[mid] ?? Number.NaN) : ((sorted[mid - 1] ?? 0) + (sorted[mid] ?? 0)) / 2;
}

/** The assets `index.html` loads before the UI can start: module scripts, module preloads, and stylesheets. */
export function initialAssets(html: string): string[] {
  const assets: string[] = [];
  for (const [tag] of html.matchAll(/<(?:script|link)\b[^>]*>/g)) {
    const attr = (name: string) => new RegExp(`\\b${name}="([^"]+)"`).exec(tag)?.[1];
    if (tag.startsWith("<script") && attr("type") === "module") {
      const src = attr("src");
      if (src !== undefined) assets.push(src);
    } else if (tag.startsWith("<link") && ["modulepreload", "stylesheet"].includes(attr("rel") ?? "")) {
      const href = attr("href");
      if (href !== undefined) assets.push(href);
    }
  }
  return assets;
}

/** `am start -W`'s TotalTime in milliseconds, or `null`. */
export function parseAmStartTotalTime(output: string): number | null {
  const match = /^TotalTime: (\d+)/m.exec(output);
  return match?.[1] === undefined ? null : Number(match[1]);
}

/**
 * In `logcat -v epoch` output, the time (seconds since the epoch) of the activity manager's START line for the app and
 * of the app's ready line, each `null` if absent.
 */
export function parseLogcatStart(logcat: string): { start: number | null; ready: number | null } {
  let start: number | null = null;
  let ready: number | null = null;
  for (const line of logcat.split("\n")) {
    const time = Number(/^\s*(\d+\.\d+)\s/.exec(line)?.[1]);
    if (!Number.isFinite(time)) continue;
    if (start === null && / START u\d+ /.test(line) && line.includes(`cmp=${APP_ID}/`)) start = time;
    if (ready === null && line.includes(UI_READY_MARKER)) ready = time;
  }
  return { start, ready };
}

/** The local time of the first `log show --style compact` entry that has the ready line, or `null`. */
export function parseIosReadyTime(logShowOutput: string): Date | null {
  for (const line of logShowOutput.split("\n")) {
    if (!line.includes(UI_READY_MARKER) || line.startsWith("Filtering the log data")) continue;
    const match = /^(\d{4})-(\d{2})-(\d{2}) (\d{2}):(\d{2}):(\d{2})\.(\d{3})/.exec(line);
    if (match === null) continue;
    const [y, mo, d, h, mi, s, ms] = match.slice(1).map(Number) as [
      number,
      number,
      number,
      number,
      number,
      number,
      number,
    ];
    return new Date(y, mo - 1, d, h, mi, s, ms);
  }
  return null;
}

function report(label: string, runs: Record<string, number>[]): void {
  runs.forEach((r, i) => {
    const parts = Object.entries(r).map(([k, v]) => `${k} ${(v / 1000).toFixed(2)} s`);
    console.log(`${label} run ${String(i + 1)}: ${parts.join(", ")}`);
  });
  const keys = Object.keys(runs[0] ?? {});
  const parts = keys.map((k) => `${k} ${(median(runs.map((r) => r[k] ?? Number.NaN)) / 1000).toFixed(2)} s`);
  console.log(`${label} median of ${String(runs.length)}: ${parts.join(", ")}`);
}

async function poll<T>(what: string, check: () => T | null, intervalMs: number): Promise<T> {
  const deadline = Date.now() + TIMEOUT_MS;
  for (;;) {
    const value = check();
    if (value !== null) return value;
    if (Date.now() > deadline) throw new Error(`timed out after ${String(TIMEOUT_MS / 1000)} s waiting for ${what}`);
    await sleep(intervalMs);
  }
}

function bundle(dist: string): void {
  const html = readFileSync(path.join(dist, "index.html"), "utf8");
  let raw = 0;
  let gzip = 0;
  for (const asset of initialAssets(html)) {
    const bytes = readFileSync(path.join(dist, asset.replace(/^\//, "")));
    const zipped = gzipSync(bytes, { level: 9 }).length;
    console.log(`${asset}: ${String(bytes.length)} B raw, ${String(zipped)} B gzip`);
    raw += bytes.length;
    gzip += zipped;
  }
  console.log(`initial chunk: ${(raw / 1024).toFixed(1)} KiB raw, ${(gzip / 1024).toFixed(1)} KiB gzip`);
}

async function androidStart(runs: number, clear: boolean): Promise<void> {
  const adb = path.join(sdkLocation(process.env, process.platform, os.homedir()), "platform-tools", "adb");
  const results: Record<string, number>[] = [];
  for (let i = 0; i < runs; i++) {
    run(adb, ["shell", "am", "force-stop", APP_ID]);
    if (clear) run(adb, ["shell", "pm", "clear", APP_ID]);
    run(adb, ["logcat", "-c"]);
    const totalTime = parseAmStartTotalTime(
      run(adb, ["shell", "am", "start", "-W", "-n", `${APP_ID}/.MainActivity`]).stdout,
    );
    const { start, ready } = await poll(
      `"${UI_READY_MARKER}" in logcat`,
      () => {
        const times = parseLogcatStart(run(adb, ["logcat", "-d", "-v", "epoch"], false).stdout);
        return times.ready === null ? null : times;
      },
      250,
    );
    if (start === null || ready === null || totalTime === null) throw new Error("logcat had no START line for the app");
    results.push({ "first frame": totalTime, interactive: Math.round((ready - start) * 1000) });
    await sleep(SETTLE_MS);
  }
  run(adb, ["shell", "am", "force-stop", APP_ID]);
  report(clear ? "android first launch" : "android cold start", results);
}

async function iosStart(deviceName: string, app: string | undefined, runs: number, clear: boolean): Promise<void> {
  const udid = findSimulator(run("xcrun", ["simctl", "list", "devices", "available", "--json"]).stdout, deviceName);
  if (udid === null) throw new Error(`no available simulator named "${deviceName}"`);
  if (clear && app === undefined) throw new Error("--clear needs --app, to reinstall the app before each run");
  run("xcrun", ["simctl", "bootstatus", udid, "-b"]);
  const results: Record<string, number>[] = [];
  for (let i = 0; i < runs; i++) {
    run("xcrun", ["simctl", "terminate", udid, APP_ID], false);
    if (clear && app !== undefined) {
      run("xcrun", ["simctl", "uninstall", udid, APP_ID], false);
      run("xcrun", ["simctl", "install", udid, app]);
    }
    const launched = new Date();
    const since = logShowTime(new Date(launched.getTime() - 1_000));
    run("xcrun", ["simctl", "launch", udid, APP_ID]);
    const ready = await poll(
      `"${UI_READY_MARKER}" in the unified log`,
      () =>
        parseIosReadyTime(
          run(
            "xcrun",
            [
              "simctl",
              "spawn",
              udid,
              "log",
              "show",
              "--start",
              since,
              "--style",
              "compact",
              "--predicate",
              `process == "BrewTheory" AND eventMessage CONTAINS "${UI_READY_MARKER}"`,
            ],
            false,
          ).stdout,
        ),
      1_000,
    );
    results.push({ interactive: ready.getTime() - launched.getTime() });
    await sleep(SETTLE_MS);
  }
  run("xcrun", ["simctl", "terminate", udid, APP_ID], false);
  report(clear ? "ios first launch" : "ios cold start", results);
}

/** Runs `just dev-app` until its stdout has the ready line, then stops it and everything it started. */
async function devStartOnce(): Promise<number> {
  const started = Date.now();
  const windows = process.platform === "win32";
  // A shell finds `just` on every platform; detached on Unix so the whole process group can be stopped.
  const child = spawn("just dev-app", { shell: true, detached: !windows, stdio: ["ignore", "pipe", "pipe"] });
  const stop = () => {
    if (child.pid === undefined) return;
    if (windows) run("taskkill", ["/pid", String(child.pid), "/T", "/F"], false);
    else process.kill(-child.pid, "SIGTERM");
  };
  try {
    return await new Promise<number>((resolve, reject) => {
      const timer = setTimeout(() => {
        reject(new Error(`no "${UI_READY_MARKER}" within ${String(TIMEOUT_MS / 1000)} s`));
      }, TIMEOUT_MS);
      const onData = (chunk: Buffer) => {
        if (chunk.toString().includes(UI_READY_MARKER)) {
          clearTimeout(timer);
          resolve(Date.now() - started);
        }
      };
      child.stdout.on("data", onData);
      child.stderr.on("data", onData);
      child.on("exit", (code) => {
        clearTimeout(timer);
        reject(new Error(`just dev-app exited (${String(code)}) before the UI was ready`));
      });
    });
  } finally {
    child.removeAllListeners("exit");
    stop();
    await sleep(SETTLE_MS);
  }
}

async function devStart(runs: number): Promise<void> {
  const results: Record<string, number>[] = [];
  for (let i = 0; i < runs; i++) results.push({ interactive: await devStartOnce() });
  report("dev-app start", results);
}

async function main(argv: string[]): Promise<void> {
  const { positionals, values } = parseArgs({
    args: argv,
    allowPositionals: true,
    options: {
      runs: { type: "string", default: "3" },
      clear: { type: "boolean", default: false },
      dist: { type: "string", default: "apps/brewtheory/dist" },
      device: { type: "string" },
      app: { type: "string" },
    },
  });
  const runs = Number(values.runs);
  if (!Number.isInteger(runs) || runs < 1) throw new Error("--runs must be a positive integer");
  const app = values.app === undefined ? undefined : path.resolve(values.app);
  switch (positionals[0]) {
    case "bundle":
      bundle(path.resolve(values.dist));
      return;
    case "android-start":
      await androidStart(runs, values.clear);
      return;
    case "ios-start":
      if (values.device === undefined) throw new Error("ios-start needs --device <simulator name>");
      await iosStart(values.device, app, runs, values.clear);
      return;
    case "dev-start":
      await devStart(runs);
      return;
    default:
      throw new Error("usage: measure.ts bundle | android-start | ios-start --device <name> | dev-start");
  }
}

if (process.argv[1] !== undefined && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).catch((error: unknown) => {
    console.error(`measure: ${error instanceof Error ? error.message : String(error)}`);
    process.exitCode = 1;
  });
}
