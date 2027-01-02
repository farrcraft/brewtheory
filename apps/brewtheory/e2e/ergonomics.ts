import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { layoutProblems } from "./layoutProblems";

/**
 * SPEC-0002's ergonomics criteria, checked on whatever the page shows (AC-19 to AC-23, AC-28). A test opens a screen, or brings it
 * into a state, and calls `expectErgonomic`. What these checks can't know:
 * - Which text is body text. They hold controls and the page's default to 16 px, and all other text to 14 px.
 * - Borders, focus rings, and icons. tokens.test.ts checks their colors.
 */

const PHONE = { width: 360, height: 640 };
const LANDSCAPE = { width: 640, height: 360 };
const DESKTOP = { width: 1280, height: 800 };

const SIZES = {
  phone: PHONE,
  "phone, landscape": LANDSCAPE,
  "320 px wide": { width: 320, height: 640 },
  desktop: DESKTOP,
  // Zooming a page to 200 % halves its size in CSS pixels, and changes nothing else about its layout.
  "desktop at 200 % zoom": { width: 640, height: 400 },
};

/** The two ways a phone enlarges text (PLAN-0004, T3 results). */
const TEXT_SETTINGS = ["iOS", "Android"] as const;

const WCAG_AA = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

/** The layout problems, once what follows the size of something else has caught up, such as a scale's numbers. */
async function settledLayoutProblems(page: Page): Promise<string[]> {
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        requestAnimationFrame(() =>
          requestAnimationFrame(() => {
            resolve();
          }),
        );
      }),
  );
  return page.evaluate(layoutProblems);
}

/** WCAG 2.2 AA, and 4.5 : 1 for large text too, where AA asks for 3 : 1. */
async function accessibilityProblems(page: Page): Promise<string[]> {
  const { violations } = await new AxeBuilder({ page })
    .withTags(WCAG_AA)
    // Experimental. It wants a row's description in its name too, but the description is only a description (NavRow).
    .disableRules(["label-content-name-mismatch"])
    .analyze();
  // The rule for AAA is the one that holds large text to 4.5 : 1. It holds other text to 7 : 1, which we don't ask for.
  const enhanced = await new AxeBuilder({ page }).withRules(["color-contrast-enhanced"]).analyze();
  const tooFaint = enhanced.violations
    .flatMap(({ nodes }) => nodes)
    .flatMap(({ target, any }) => {
      const { contrastRatio } = (any[0]?.data ?? {}) as { contrastRatio?: number };
      return contrastRatio !== undefined && contrastRatio < 4.5
        ? [`contrast too low: ${target.join(" ")} has ${String(contrastRatio)} : 1`]
        : [];
    });
  return [
    ...violations.flatMap(({ id, help, nodes }) =>
      nodes.map(({ target }) => `accessibility (${id}): ${help}: ${target.join(" ")}`),
    ),
    ...tooFaint,
  ];
}

/** AC-20 and AC-21 ask more of the primary result: its size against the body's, and 7 : 1. Only a screen with a plate has one. */
async function primaryResultProblems(page: Page): Promise<string[]> {
  const selector = "[data-primary-result]";
  if ((await page.locator(selector).count()) === 0) return [];
  const small = await page.evaluate((primary) => {
    const size = (element: Element) => parseFloat(getComputedStyle(element).fontSize);
    // A text in place of the value isn't a result.
    const number = document.querySelector(`${primary}[data-primary-result=value] > :first-child`);
    const least = Math.max(32, 2 * size(document.body));
    return number !== null && size(number) < least
      ? [`primary result too small: ${String(size(number))} px, not ${String(least)} px`]
      : [];
  }, selector);
  const { passes, violations } = await new AxeBuilder({ page })
    .include(selector)
    .withRules(["color-contrast-enhanced"])
    .analyze();
  const ratios = [...passes, ...violations]
    .flatMap(({ nodes }) => nodes)
    .flatMap(({ any }) => (any[0]?.data as { contrastRatio?: number } | undefined)?.contrastRatio ?? []);
  if (ratios.length === 0) return ["primary result: its contrast can't be read"];
  return [
    ...small,
    ...ratios.filter((ratio) => ratio < 7).map((ratio) => `primary result too faint: ${String(ratio)} : 1`),
  ];
}

/** Doubles the text as a phone's setting does, and returns how to undo it. */
async function enlargeText(page: Page, setting: (typeof TEXT_SETTINGS)[number]): Promise<() => Promise<void>> {
  await page.evaluate((how) => {
    // What display.ts measures on such a phone.
    if (how === "Android") document.documentElement.style.setProperty("--text-scale", "2");
    // iOS enlarges the rem, so spacing grows as well. Android enlarges only fonts, whatever their unit.
    const elements =
      how === "iOS" ? [document.documentElement] : [...document.body.querySelectorAll<HTMLElement>("*"), document.body];
    const sizes = elements.map((element) => parseFloat(getComputedStyle(element).fontSize));
    elements.forEach((element, index) => {
      element.dataset.enlarged = element.style.fontSize;
      element.style.fontSize = `${String((sizes[index] ?? 0) * 2)}px`;
    });
  }, setting);
  return () =>
    page.evaluate(() => {
      for (const element of document.querySelectorAll<HTMLElement>("[data-enlarged]")) {
        element.style.fontSize = element.dataset.enlarged ?? "";
        delete element.dataset.enlarged;
      }
      document.documentElement.style.setProperty("--text-scale", "1");
    });
}

/**
 * Every problem with what the page shows now, at each test size, in both appearances, and with text at 200 %. It leaves the
 * page at the desktop size, in light appearance.
 */
export async function ergonomicsProblems(page: Page): Promise<string[]> {
  const found: string[] = [];
  const add = (where: string, problems: string[]) => found.push(...problems.map((problem) => `${where}: ${problem}`));
  // Without reduced motion, a color could be read halfway through its transition.
  const appearance = (colorScheme: "light" | "dark") => page.emulateMedia({ colorScheme, reducedMotion: "reduce" });
  await page.evaluate(() => document.fonts.ready.then(() => undefined));

  for (const [name, viewport] of Object.entries(SIZES)) {
    await page.setViewportSize(viewport);
    add(name, await settledLayoutProblems(page));
  }
  for (const size of ["phone", "phone, landscape", "desktop"] as const) {
    await page.setViewportSize(SIZES[size]);
    for (const setting of TEXT_SETTINGS) {
      const undo = await enlargeText(page, setting);
      add(`${size} with ${setting} text at 200 %`, await settledLayoutProblems(page));
      await undo();
    }
    // Turning the phone changes no color.
    if (size === "phone, landscape") continue;
    for (const colorScheme of ["dark", "light"] as const) {
      await appearance(colorScheme);
      add(`${size}, ${colorScheme}`, [...(await accessibilityProblems(page)), ...(await primaryResultProblems(page))]);
    }
  }
  return found;
}

/** Fails with a list of every problem that `ergonomicsProblems` finds. */
export async function expectErgonomic(page: Page, state: string): Promise<void> {
  await test.step(`ergonomics: ${state}`, async () => {
    expect(await ergonomicsProblems(page), state).toEqual([]);
  });
}
