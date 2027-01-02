import os from "node:os";
import path from "node:path";
import process from "node:process";
import { setTimeout as sleep } from "node:timers/promises";
import { sdkLocation } from "../../repo-tools/src/android.ts";
import type { Point } from "./page.ts";
import { APP_ID, run, runToFile, type Phone } from "./phone.ts";
import type { Session } from "./webdriver.ts";

/** From `android.text.InputType`: a number, with a decimal separator. */
const TYPE_CLASS_MASK = 0xf;
const TYPE_CLASS_NUMBER = 0x2;
const TYPE_NUMBER_FLAG_DECIMAL = 0x2000;

/** Why `dumpsys input_method` doesn't show an open decimal keyboard, or `null` if it does. */
export function androidKeyboardProblem(dump: string): string | null {
  if (!dump.includes("mInputShown=true")) return "no keyboard is open";
  const types = [...dump.matchAll(/\binputType=0x([0-9a-f]+)/g)].map((match) => parseInt(match[1] ?? "", 16));
  const isDecimal = types.some(
    (type) => (type & TYPE_CLASS_MASK) === TYPE_CLASS_NUMBER && (type & TYPE_NUMBER_FLAG_DECIMAL) !== 0,
  );
  return isDecimal ? null : `the field asks for input types ${types.map((type) => type.toString(16)).join(", ")}`;
}

/** How far down the status bar reaches, in the screen's pixels, from `dumpsys window`. */
export function statusBarBottom(dump: string): number | null {
  const bottom = /type=statusBars frame=\[\d+,\d+\]\[\d+,(\d+)\]/.exec(dump)?.[1];
  return bottom === undefined ? null : Number(bottom);
}

/** An Android emulator, driven through adb. Appium is only the way into the webview. */
export function androidPhone(): Phone {
  const sdk = sdkLocation(process.env, process.platform, os.homedir());
  const adb = path.join(sdk, "platform-tools", "adb");
  const shell = (...args: string[]) => run(adb, ["shell", ...args]);
  const isRunning = () => run(adb, ["shell", "pidof", APP_ID], false).trim() !== "";
  const launch = () => {
    shell("am", "start", "-W", "-n", `${APP_ID}/.MainActivity`);
  };
  let webView: Point | undefined;
  /** The webview's corner on the screen. It doesn't move while the test runs, and asking takes seconds. */
  const webViewCorner = async (session: Session) => (webView ??= await session.corner("//android.webkit.WebView"));
  return {
    capabilities: {
      platformName: "Android",
      "appium:automationName": "UiAutomator2",
      "appium:appPackage": APP_ID,
      "appium:appActivity": ".MainActivity",
      "appium:autoLaunch": false,
      "appium:noReset": true,
      // The app ends and starts again during the test, and its webview with it.
      "appium:recreateChromeDriverSessions": true,
      // Emulators are slow, most of all in CI. The defaults are 20 s and 30 s.
      "appium:adbExecTimeout": 120_000,
      "appium:uiautomator2ServerLaunchTimeout": 120_000,
      "appium:newCommandTimeout": 300,
    },
    environment: { ANDROID_HOME: sdk },
    largeText: { textScale: 2 },
    reset: () => {
      shell("pm", "clear", APP_ID);
    },
    launch,
    endBySystem: async () => {
      // `am kill` ends only what is in the background, as the system does.
      shell("input", "keyevent", "KEYCODE_HOME");
      for (let attempt = 0; attempt < 15; attempt++) {
        await sleep(1_000);
        shell("am", "kill", APP_ID);
        if (!isRunning()) return;
      }
      throw new Error("the system didn't end the app in the background");
    },
    setLargeText: (isLarge) => {
      shell("settings", "put", "system", "font_scale", isLarge ? "2.0" : "1.0");
      // A running app shows the new size in a new webview, and Appium may stay with the old one.
      shell("am", "force-stop", APP_ID);
      if (isLarge) launch();
    },
    tap: async (session, { x, y }, pixelRatio) => {
      // A busy emulator can take over 5 s to start the app, and then asks whether to close it.
      if (shell("dumpsys", "window", "windows").includes(`Application Not Responding: ${APP_ID}`)) {
        console.log("  Android said that the app isn't responding. Waiting for it.");
        await session.press('//*[@resource-id="android:id/aerr_wait"]');
      }
      const corner = await webViewCorner(session);
      const pixels = [corner.x + x * pixelRatio, corner.y + y * pixelRatio].map((value) => String(Math.round(value)));
      shell("input", "tap", ...pixels);
    },
    type: (_session, text) => {
      shell("input", "text", text);
      return Promise.resolve();
    },
    statusBarProblem: async (session, areaTop, pixelRatio) => {
      const bar = statusBarBottom(shell("dumpsys", "window"));
      if (bar === null) return "there is no status bar to compare with";
      const top = Math.round((await webViewCorner(session)).y + areaTop * pixelRatio);
      // Half a CSS pixel may be lost on the way.
      return top < bar - pixelRatio
        ? `the screen area starts at ${String(top)}, under the status bar, which ends at ${String(bar)}`
        : null;
    },
    decimalKeyboardProblem: () => Promise.resolve(androidKeyboardProblem(shell("dumpsys", "input_method"))),
    backButton: {
      press: () => {
        shell("input", "keyevent", "KEYCODE_BACK");
      },
      isAppInFront: () =>
        /(?:topResumedActivity|mResumedActivity)=.*$/m
          .exec(shell("dumpsys", "activity", "activities"))?.[0]
          .includes(APP_ID) ?? false,
    },
    screenshot: (file) => {
      runToFile(adb, ["exec-out", "screencap", "-p"], file);
    },
  };
}
