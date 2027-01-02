import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import type { Point } from "./page.ts";
import type { Session } from "./webdriver.ts";

export const APP_ID = "com.farrcraft.brewtheory";

/** What the two platforms do differently. */
export interface Phone {
  readonly capabilities: Record<string, unknown>;
  /** What Appium needs in its environment. */
  readonly environment: Record<string, string>;
  /** The webview's text size at the largest setting up to 200 %, to check that the setting has arrived (T3 results). */
  readonly largeText: { rootFontPx: number } | { textScale: number };
  /** Ends the app and empties what it stored. */
  reset(): void;
  launch(): void;
  /** Ends the app the way the system does when it needs room. */
  endBySystem(): Promise<void>;
  /** May end the app, and starts it again if the text is to be large. */
  setLargeText(isLarge: boolean): void;
  tap(session: Session, point: Point, pixelRatio: number): Promise<void>;
  /** Types on the open keyboard. */
  type(session: Session, text: string): Promise<void>;
  /** Why the open keyboard isn't a decimal one, or `null` if it is. */
  decimalKeyboardProblem(session: Session): Promise<string | null>;
  /** Whether the status bar covers the screen area, which starts at `areaTop` in the webview. Only where it can be measured. */
  statusBarProblem?(session: Session, areaTop: number, pixelRatio: number): Promise<string | null>;
  /** The system's back button, on the platform that has one. */
  readonly backButton?: { press: () => void; isAppInFront: () => boolean };
  screenshot(file: string): void;
}

/** A device that stops answering would otherwise hold the test up for good. */
const COMMAND_TIMEOUT_MS = 180_000;

/** Runs a command without a shell and returns what it prints. Throws if it fails, unless `check` is false. */
export function run(command: string, args: string[], check = true): string {
  const { status, stdout, stderr, error } = spawnSync(command, args, {
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
    timeout: COMMAND_TIMEOUT_MS,
  });
  if (check && status !== 0) {
    throw new Error(`${command} ${args.join(" ")} failed: ${error?.message ?? (stderr.trim() || stdout.trim())}`);
  }
  return stdout;
}

/** Runs a command whose output is a picture. */
export function runToFile(command: string, args: string[], file: string): void {
  writeFileSync(file, spawnSync(command, args, { maxBuffer: 64 * 1024 * 1024, timeout: COMMAND_TIMEOUT_MS }).stdout);
}
