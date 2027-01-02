/**
 * The native smoke test of the `mobile` workflow (SPEC-0002 AC-34, PLAN-0004 T17): what the browser tests can't see of the app on
 * an Android emulator and an iOS simulator. It starts Appium, and expects the app on a running device, where
 * `tools/repo-tools/src/mobile-smoke.ts` leaves it. It empties the app's stored data and, while it runs, changes the text size.
 *
 * Usage:
 *   node tools/native-smoke/src/main.ts android --out <dir>
 *   node tools/native-smoke/src/main.ts ios --device <simulator name> --wda <WebDriverAgentRunner-Runner.app> --out <dir>
 */
import { spawn } from "node:child_process";
import { createWriteStream, mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import process from "node:process";
import { setTimeout as sleep } from "node:timers/promises";
import { parseArgs } from "node:util";
import { androidPhone } from "./android.ts";
import { iosPhone } from "./ios.ts";
import type { Phone } from "./phone.ts";
import { smoke } from "./smoke.ts";
import { Session, isReady } from "./webdriver.ts";

const PORT = 4723;
const PACKAGE = path.resolve(import.meta.dirname, "..");

/** Starts Appium and returns how to stop it. Its drivers are this package's dependencies, which it finds by itself here. */
async function startAppium(log: string, environment: Record<string, string>): Promise<() => void> {
  if (await isReady(PORT)) throw new Error(`something already listens on port ${String(PORT)}`);
  const args = ["node_modules/appium/index.js", "server", "--address", "127.0.0.1", "--port", String(PORT)];
  // The driver for the webview has to match the emulator's WebView.
  args.push("--allow-insecure", "uiautomator2:chromedriver_autodownload", "--log-no-colors");
  const server = spawn(process.execPath, args, {
    cwd: PACKAGE,
    env: { ...process.env, ...environment },
    stdio: ["ignore", "pipe", "pipe"],
  });
  const file = createWriteStream(log);
  server.stdout.pipe(file);
  server.stderr.pipe(file);
  const stop = () => {
    server.kill();
  };
  for (let attempt = 0; attempt < 60; attempt++) {
    if (await isReady(PORT)) return stop;
    if (server.exitCode !== null) break;
    await sleep(1_000);
  }
  stop();
  throw new Error(`Appium didn't start; see ${log}`);
}

function choosePhone(platform: string | undefined, device: string | undefined, wda: string | undefined): Phone {
  if (platform === "android") return androidPhone();
  if (platform === "ios" && device !== undefined && wda !== undefined) return iosPhone(device, path.resolve(wda));
  throw new Error("usage: main.ts android --out <dir> | ios --device <name> --wda <path> --out <dir>");
}

async function main(argv: string[]): Promise<void> {
  const { positionals, values } = parseArgs({
    args: argv,
    allowPositionals: true,
    options: { device: { type: "string" }, wda: { type: "string" }, out: { type: "string" } },
  });
  const phone = choosePhone(positionals[0], values.device, values.wda);
  const out = path.resolve(values.out ?? "native-smoke");
  mkdirSync(out, { recursive: true });

  const stopAppium = await startAppium(path.join(out, "appium.log"), phone.environment);
  let session: Session | undefined;
  try {
    phone.setLargeText(false);
    phone.reset();
    const started = Date.now();
    session = await Session.start(PORT, phone.capabilities);
    console.log(`session after ${String(Math.round((Date.now() - started) / 1000))} s`);
    phone.launch();
    const problems = await smoke(phone, session, out);
    if (problems.length > 0) throw new Error(`${String(problems.length)} problems:\n${problems.join("\n")}`);
  } catch (error) {
    phone.screenshot(path.join(out, "failed.png"));
    const source = await session?.source().catch(String);
    writeFileSync(path.join(out, "failed.xml"), source ?? "");
    throw error;
  } finally {
    phone.setLargeText(false);
    await session?.end().catch(() => undefined);
    stopAppium();
  }
  console.log(`native-smoke: passed; artifacts in ${out}`);
}

main(process.argv.slice(2)).catch((error: unknown) => {
  console.error(`native-smoke: ${error instanceof Error ? error.message : String(error)}`);
  process.exitCode = 1;
});
