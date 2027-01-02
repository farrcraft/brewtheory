/** The steps of the native smoke test, on reference calculator A (SPEC-0002 AC-34, AC-31, and AC-3 on Android). */
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { layoutProblems } from "../../../apps/brewtheory/e2e/layoutProblems.ts";
import { findControl, plateProblems, readArea, readState } from "./page.ts";
import type { Phone } from "./phone.ts";
import type { Session } from "./webdriver.ts";

type State = ReturnType<typeof readState>;

const HOME = "BrewTheory";
const CALCULATOR = "Reference A";
const GRAVITY = "1.050";
/** With the default volume. The simulators and emulators are set to the United States. */
const RESULT = "158.0 °F";
const DETAIL = "How is this calculated? Test temperature";
const TIMEOUT_MS = 60_000;
/** No keyboard is lower than this. */
const KEYBOARD_MIN_PX = 100;
/** For animations, and for what follows the size of something else. */
const SETTLE_MS = 1_500;

/** What the test does, on either platform. */
class Smoke {
  readonly #phone: Phone;
  readonly #session: Session;
  readonly #out: string;
  readonly problems: string[] = [];

  constructor(phone: Phone, session: Session, out: string) {
    this.#phone = phone;
    this.#session = session;
    this.#out = out;
  }

  /** Waits until the page is as expected. The page may reload meanwhile. */
  async #until(what: string, isDone: (state: State) => boolean): Promise<State> {
    const deadline = Date.now() + TIMEOUT_MS;
    let last = "nothing";
    while (Date.now() < deadline) {
      try {
        const state = await this.#session.page(readState);
        if (isDone(state)) return state;
        last = JSON.stringify(state);
      } catch (error) {
        last = String(error);
        await this.#session.toNative();
      }
      await sleep(500);
    }
    throw new Error(`timed out waiting for ${what}; the page has ${last}`);
  }

  async #tap(name: string): Promise<void> {
    await sleep(SETTLE_MS);
    const point = await this.#session.page(findControl, name);
    if (point === null) throw new Error(`there is no control named "${name}"`);
    const { pixelRatio } = await this.#session.page(readState);
    await this.#phone.tap(this.#session, point, pixelRatio);
  }

  async #openCalculator(): Promise<void> {
    await this.#until("home", ({ heading }) => heading === HOME);
    await this.#tap(CALCULATOR);
    await this.#until("the calculator", ({ heading }) => heading === CALCULATOR);
  }

  /** The first keyboard after a start can take seconds. */
  async #waitForKeyboard(heightBefore: number): Promise<void> {
    const deadline = Date.now() + TIMEOUT_MS;
    while ((await this.#session.page(readArea)).height > heightBefore - KEYBOARD_MIN_PX) {
      if (Date.now() > deadline) throw new Error("the page never made room for a keyboard");
      await sleep(500);
    }
    await sleep(SETTLE_MS);
  }

  #check(where: string, found: readonly string[]): void {
    for (const problem of found) console.log(`  PROBLEM ${where}: ${problem}`);
    this.problems.push(...found.map((problem) => `${where}: ${problem}`));
  }

  #screenshot(name: string): void {
    this.#phone.screenshot(path.join(this.#out, `${name}.png`));
  }

  async #checkLayout(where: string): Promise<void> {
    await sleep(SETTLE_MS);
    this.#screenshot(where.replaceAll(" ", "-"));
    this.#check(where, await this.#session.page(layoutProblems));
  }

  /** AC-34: the primary result is in view at first, and a field opens a decimal keyboard that leaves room for both. */
  async typeGravity(): Promise<void> {
    await this.#openCalculator();
    await sleep(SETTLE_MS);
    this.#screenshot("calculator");
    this.#check("the calculator", await this.#session.page(plateProblems));

    const { top, height } = await this.#session.page(readArea);
    const { pixelRatio } = await this.#session.page(readState);
    const covered = await this.#phone.statusBarProblem?.(this.#session, top, pixelRatio);
    this.#check("the calculator", covered == null ? [] : [covered]);

    await this.#tap("Gravity");
    await this.#waitForKeyboard(height);
    this.#screenshot("keyboard");
    const problem = await this.#phone.decimalKeyboardProblem(this.#session);
    this.#check("the keyboard", problem === null ? [] : [problem]);
    this.#check("the calculator with the keyboard", await this.#session.page(plateProblems));
    await this.#phone.type(this.#session, GRAVITY);
    await this.#until(RESULT, ({ result }) => result.startsWith(RESULT));
  }

  /** AC-31: what was typed is back after the system has ended the app. */
  async restore(): Promise<void> {
    await this.#session.toNative();
    await this.#phone.endBySystem();
    this.#phone.launch();
    await this.#openCalculator();
    await this.#until("the restored input", ({ gravity, result }) => gravity === GRAVITY && result.startsWith(RESULT));
  }

  /** AC-3: back closes a sheet, then goes home, then leaves the app. */
  async goBack({ press, isAppInFront }: NonNullable<Phone["backButton"]>): Promise<void> {
    await this.#tap(DETAIL);
    await this.#until("the sheet", ({ isSheetOpen }) => isSheetOpen);
    await sleep(SETTLE_MS);
    press();
    await this.#until("the calculator without the sheet", (s) => !s.isSheetOpen && s.heading === CALCULATOR);
    press();
    await this.#until("home", ({ heading }) => heading === HOME);
    if (!isAppInFront()) throw new Error("the app isn't in front, although it shows home");
    await this.#session.toNative();
    press();
    await sleep(2 * SETTLE_MS);
    if (isAppInFront()) this.#check("back", ["it didn't leave the app from home"]);
    // The app ends itself some time after back leaves it. Starting it again before that would end the new one too.
    await this.#phone.endBySystem();
    this.#phone.launch();
    await this.#openCalculator();
  }

  /** AC-34: with the largest text up to 200 %, nothing is cut off and nothing scrolls sideways. */
  async enlargeText(): Promise<void> {
    await this.#session.toNative();
    this.#phone.setLargeText(true);
    // Android starts at home again. iOS changes the page in place.
    await sleep(2 * SETTLE_MS);
    const { largeText } = this.#phone;
    const { heading } = await this.#until("large text", (state) =>
      Object.entries(largeText).every(([key, value]) => state[key as keyof typeof largeText] === value),
    );
    if (heading === HOME) await this.#openCalculator();
    await this.#until("the result", ({ result }) => result.startsWith(RESULT));
    await this.#checkLayout("large text on the calculator");
    await this.#tap(DETAIL);
    await this.#until("the sheet", ({ isSheetOpen }) => isSheetOpen);
    await this.#checkLayout("large text on the formula detail");
    await this.#tap("Close");
    await this.#until("the calculator", ({ isSheetOpen }) => !isSheetOpen);
    await this.#tap("Home");
    await this.#until("home", ({ heading: now }) => now === HOME);
    await this.#checkLayout("large text on home");
  }
}

/** Runs every step and returns the problems. A step that can't go on throws. */
export async function smoke(phone: Phone, session: Session, out: string): Promise<string[]> {
  const test = new Smoke(phone, session, out);
  const { backButton } = phone;
  const steps: [string, () => Promise<void>][] = [
    ["the result in view, and a decimal keyboard (AC-34)", () => test.typeGravity()],
    ["inputs after the system ends the app (AC-31)", () => test.restore()],
  ];
  if (backButton !== undefined) {
    steps.push(["back (AC-3)", () => test.goBack(backButton)]);
  }
  steps.push(["the largest text up to 200 % (AC-34)", () => test.enlargeText()]);
  for (const [name, step] of steps) {
    console.log(name);
    await step();
  }
  return test.problems;
}
