import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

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

/** The layout problems on the page as it is now. This function runs in the browser, so it can't use anything outside it. */
function layoutProblems(): string[] {
  const MIN_TARGET = 48;
  const MIN_GAP = 8;
  const MIN_CONTROL_TEXT = 16;
  const MIN_TEXT = 14;
  /** Layout works in fractions of a pixel. */
  const ROUNDING = 0.1;
  // A region takes focus only so that the keyboard can scroll it. Pressing it does nothing.
  const CONTROLS =
    "a[href], button, input:not([type=hidden]), select, summary, textarea, [role=button], [role=link], [tabindex]:not([tabindex^='-'], [role=region])";

  interface Box {
    left: number;
    top: number;
    right: number;
    bottom: number;
  }

  const problems: string[] = [];
  const px = (value: number) => `${String(Math.round(value * 10) / 10)} px`;
  const quote = (text: string) => `"${text.trim().replace(/\s+/g, " ").slice(0, 40)}"`;
  const describe = (element: Element) =>
    `${element.tagName.toLowerCase()} ${quote(element.getAttribute("aria-label") ?? (element.textContent || element.id))}`;

  // Nothing outside an open modal sheet can be used.
  const area = [...document.querySelectorAll("dialog:modal")].at(-1) ?? document.body;
  // Further down, text passes under a plate that sticks to the top. Here nothing may cover anything.
  // The same goes for a sheet's body and its header.
  for (const element of [area, ...area.querySelectorAll("*")]) element.scrollTop = 0;
  // Text for screen readers only is clipped to nothing on purpose.
  const clipped = (element: Element | null): boolean =>
    element !== null && (getComputedStyle(element).clipPath === "inset(50%)" || clipped(element.parentElement));
  const visible = (element: Element) =>
    element.checkVisibility({ visibilityProperty: true }) && element.getClientRects().length > 0 && !clipped(element);

  // Targets. Pressing a label presses the control inside it.
  const targets = new Set(
    [...area.querySelectorAll(CONTROLS)].filter(visible).map((control) => control.closest("label") ?? control),
  );
  const boxes = [...targets].map((element) => ({ element, box: element.getBoundingClientRect() }));
  boxes.forEach(({ element, box }, index) => {
    if (Math.min(box.width, box.height) < MIN_TARGET - ROUNDING) {
      problems.push(`target too small: ${describe(element)} is ${px(box.width)} × ${px(box.height)}`);
    }
    for (const other of boxes.slice(index + 1)) {
      const across = Math.max(other.box.left - box.right, box.left - other.box.right, 0);
      const down = Math.max(other.box.top - box.bottom, box.top - other.box.bottom, 0);
      const gap = Math.hypot(across, down);
      if (gap < MIN_GAP - ROUNDING) {
        problems.push(`targets too close: ${describe(element)} and ${describe(other.element)} are ${px(gap)} apart`);
      }
    }
  });

  // Sideways scrolling, of the page or of a part of it.
  for (const element of [document.documentElement, area, ...area.querySelectorAll("*")]) {
    const scrolls = element === document.documentElement || /auto|scroll/.test(getComputedStyle(element).overflowX);
    if (scrolls && element.scrollWidth > element.clientWidth) {
      problems.push(
        `scrolls sideways: ${element.tagName.toLowerCase()} by ${px(element.scrollWidth - element.clientWidth)}`,
      );
    }
  }

  // Text sizes.
  const fontSize = (element: Element) => parseFloat(getComputedStyle(element).fontSize);
  if (fontSize(document.body) < MIN_CONTROL_TEXT) {
    problems.push(`text too small: the page's default is ${px(fontSize(document.body))}`);
  }
  for (const control of area.querySelectorAll("input, select, textarea")) {
    if (visible(control) && fontSize(control) < MIN_CONTROL_TEXT) {
      problems.push(`text too small: ${describe(control)} has ${px(fontSize(control))}`);
    }
  }

  // Text on the page, line by line.
  const lines: { node: Node; text: string; box: Box }[] = [];
  const walker = document.createTreeWalker(area, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    const text = node.textContent ?? "";
    const parent = node.parentElement;
    if (parent === null || text.trim() === "" || !visible(parent)) continue;
    const size = fontSize(parent);
    const least = parent.closest("button") === null ? MIN_TEXT : MIN_CONTROL_TEXT;
    if (size < least) problems.push(`text too small: ${quote(text)} has ${px(size)}`);

    const range = document.createRange();
    range.selectNodeContents(node);
    for (const { left, right, top, bottom, width } of range.getClientRects()) {
      if (width === 0) continue;
      // A line's box includes space above and below the letters, which may overlap another line's. Keep the letters.
      const middle = (top + bottom) / 2;
      lines.push({ node, text, box: { left, right, top: middle - size * 0.35, bottom: middle + size * 0.35 } });
    }
  }

  // Text that is cut off, or that sticks out of its control.
  const cutOff = new Set<string>();
  for (const { node, text, box } of lines) {
    // What can be scrolled into view isn't cut off by anything further out.
    let [checkAcross, checkDown] = [true, true];
    for (let element = node.parentElement; element !== null && element !== area; element = element.parentElement) {
      const { overflowX, overflowY } = getComputedStyle(element);
      if (/auto|scroll/.test(overflowX)) checkAcross = false;
      if (/auto|scroll/.test(overflowY)) checkDown = false;
      const isTarget = targets.has(element);
      const outer = element.getBoundingClientRect();
      const across =
        (isTarget || overflowX !== "visible") && (box.left < outer.left - 1 || box.right > outer.right + 1);
      const down = (isTarget || overflowY !== "visible") && (box.top < outer.top - 1 || box.bottom > outer.bottom + 1);
      if ((checkAcross && across) || (checkDown && down))
        cutOff.add(`text cut off: ${quote(text)} by ${describe(element)}`);
    }
    if (checkAcross && (box.left < -1 || box.right > document.documentElement.clientWidth + 1)) {
      cutOff.add(`text cut off: ${quote(text)} by the edge of the screen`);
    }
  }
  for (const input of area.querySelectorAll("input:not([type=radio], [type=checkbox])")) {
    const { paddingTop, paddingBottom } = getComputedStyle(input);
    const room = input.clientHeight - parseFloat(paddingTop) - parseFloat(paddingBottom);
    if (visible(input) && room < fontSize(input)) cutOff.add(`text cut off: in ${describe(input)}`);
  }
  problems.push(...cutOff);

  // Text on top of other text.
  const overlaps = new Set<string>();
  lines.forEach(({ node, text, box }, index) => {
    for (const other of lines.slice(index + 1)) {
      const across = Math.min(box.right, other.box.right) - Math.max(box.left, other.box.left);
      const down = Math.min(box.bottom, other.box.bottom) - Math.max(box.top, other.box.top);
      if (other.node !== node && across > 1 && down > 1) {
        overlaps.add(`text overlaps: ${quote(text)} and ${quote(other.text)}`);
      }
    }
  });
  problems.push(...overlaps);

  // Controls that no scrolling brings out from under something else, or into view at all.
  const canPress = (element: Element) => {
    // Script can scroll what the brewer can't.
    for (let outer = element.parentElement; outer !== null; outer = outer.parentElement) {
      if (/hidden|clip/.test(getComputedStyle(outer).overflowY)) outer.scrollTop = 0;
    }
    const { left, top, width, height } = element.getBoundingClientRect();
    return element.contains(document.elementFromPoint(left + width / 2, top + height / 2));
  };
  for (const element of targets) {
    const isReachable = (["end", "center", "start"] as const).some((block) => {
      element.scrollIntoView({ block, behavior: "instant" });
      return canPress(element);
    });
    if (!isReachable) problems.push(`can't be reached: ${describe(element)}`);
  }
  return problems;
}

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
