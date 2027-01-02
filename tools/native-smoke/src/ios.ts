import { setTimeout as sleep } from "node:timers/promises";
import { findSimulator } from "../../repo-tools/src/mobile-smoke.ts";
import { APP_ID, run, type Phone } from "./phone.ts";
import type { Session } from "./webdriver.ts";

/** The names of the keys on the keyboard in Appium's XML of the screen. */
export function keysOf(source: string): string[] {
  return [...source.matchAll(/<XCUIElementTypeKey\b[^>]*?\bname="([^"]*)"/g)].map((match) => match[1] ?? "");
}

/** Why these aren't the keys of a decimal keyboard, or `null` if they are. */
export function iosKeyboardProblem(keys: readonly string[]): string | null {
  if (keys.length === 0) return "no keyboard is open";
  const isDecimal = keys.includes("0") && keys.includes("9") && (keys.includes(".") || keys.includes(","));
  return isDecimal && !keys.some((key) => /^[a-z]$/i.test(key)) ? null : `the keyboard has the keys ${keys.join(" ")}`;
}

/** An iOS simulator. `wda` is the folder with a WebDriverAgent that is already built, which saves minutes. */
export function iosPhone(deviceName: string, wda: string): Phone {
  const udid = findSimulator(run("xcrun", ["simctl", "list", "devices", "available", "--json"]), deviceName);
  if (udid === null) throw new Error(`no available simulator named "${deviceName}"`);
  const simctl = (command: string, ...args: string[]) => run("xcrun", ["simctl", command, udid, ...args]);
  return {
    capabilities: {
      platformName: "iOS",
      "appium:automationName": "XCUITest",
      "appium:udid": udid,
      "appium:bundleId": APP_ID,
      "appium:autoLaunch": false,
      "appium:noReset": true,
      "appium:usePreinstalledWDA": true,
      "appium:prebuiltWDAPath": wda,
      "appium:wdaLaunchTimeout": 300_000,
      // The webview's process has an id of its own. Appium looks only for the app's, and finds nothing (T3 results).
      "appium:additionalWebviewBundleIds": ["*"],
      "appium:webviewConnectTimeout": 30_000,
      "appium:connectHardwareKeyboard": false,
      "appium:forceSimulatorSoftwareKeyboardPresence": true,
      "appium:newCommandTimeout": 300,
    },
    environment: {},
    // `accessibility-large`, which is 194 %. The next one is over 200 %.
    largeText: { rootFontPx: 33 },
    reset: () => {
      const app = simctl("get_app_container", APP_ID, "app").trim();
      const copy = run("mktemp", ["-d"]).trim();
      run("cp", ["-R", app, copy]);
      simctl("uninstall", APP_ID);
      simctl("install", `${copy}/${app.split("/").at(-1) ?? ""}`);
    },
    launch: () => {
      simctl("launch", APP_ID);
    },
    endBySystem: async () => {
      simctl("terminate", APP_ID);
      await sleep(1_000);
    },
    setLargeText: (isLarge) => {
      simctl("ui", "content_size", isLarge ? "accessibility-large" : "large");
    },
    tap: async (session, { x, y }) => {
      await session.native("mobile: tap", { x, y });
    },
    type: async (session, text) => {
      for (const key of text) await session.press(`//XCUIElementTypeKey[@name="${key}"]`);
    },
    decimalKeyboardProblem: async (session) => iosKeyboardProblem(keysOf(await session.source())),
    screenshot: (file) => {
      simctl("io", "screenshot", file);
    },
  };
}
