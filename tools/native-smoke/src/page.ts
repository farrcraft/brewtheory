/**
 * What the smoke test asks the page. These functions run in the app's webview, so they can't use anything outside themselves.
 */

/** A place on the screen, in CSS pixels. */
export interface Point {
  x: number;
  y: number;
}

/**
 * The middle of the control with this accessible name, scrolled into view, or `null` if it isn't there. In an open sheet only
 * the sheet's controls count.
 */
export function findControl(name: string): Point | null {
  const nameOf = (element: Element): string => {
    const ids = element.getAttribute("aria-labelledby")?.split(" ") ?? [];
    const label = element instanceof HTMLInputElement ? element.labels?.[0] : undefined;
    return (
      (element.getAttribute("aria-label") ??
        ids.map((id) => document.getElementById(id)?.textContent ?? "").join(" ")) ||
      (label ?? element).textContent ||
      ""
    ).trim();
  };
  const area = document.querySelector("dialog:modal") ?? document.body;
  const control = [...area.querySelectorAll("button, input")].find((element) => nameOf(element) === name);
  if (control === undefined) return null;
  control.scrollIntoView({ block: "nearest", behavior: "instant" });
  const { left, top, width, height } = control.getBoundingClientRect();
  const view = window.visualViewport;
  return { x: left + width / 2 - (view?.offsetLeft ?? 0), y: top + height / 2 - (view?.offsetTop ?? 0) };
}

/** What the test compares: where the app is, what it shows, and how large the webview draws text. */
export function readState() {
  const primary = document.querySelector("[data-primary-result]");
  const gravity = [...document.querySelectorAll("label")].find(({ textContent }) => textContent === "Gravity");
  const root = document.documentElement;
  return {
    heading: document.querySelector("h1")?.textContent ?? "",
    isSheetOpen: document.querySelector("dialog:modal") !== null,
    result: primary?.textContent.trim() ?? "",
    gravity: gravity?.control instanceof HTMLInputElement ? gravity.control.value : null,
    rootFontPx: parseFloat(getComputedStyle(root).fontSize),
    textScale: parseFloat(getComputedStyle(root).getPropertyValue("--text-scale")),
    pixelRatio: window.devicePixelRatio,
  };
}

/** What is wrong with where the plate is, and the field with focus if there is one (SPEC-0002 R-26, AC-22, AC-42). */
export function plateProblems(): string[] {
  const view = window.visualViewport;
  const area = document.body.getBoundingClientRect();
  const top = Math.max(area.top, view?.offsetTop ?? 0);
  const bottom = Math.min(area.bottom, (view?.offsetTop ?? 0) + (view?.height ?? window.innerHeight));
  const plate = document.querySelector("[data-primary-result]")?.closest("[role=group]");
  if (plate == null) return ["there is no plate"];
  const problems: string[] = [];
  const check = (what: string, element: Element, from: number) => {
    const box = element.getBoundingClientRect();
    if (box.top < from - 1 || box.bottom > bottom + 1) {
      const px = (value: number) => String(Math.round(value));
      problems.push(`${what} isn't in view: ${px(box.top)} to ${px(box.bottom)}, of ${px(from)} to ${px(bottom)}`);
    }
  };
  check("the plate", plate, top);
  const field = document.activeElement;
  // The plate must not cover the field, which scrolls under it.
  if (field instanceof HTMLInputElement) check("the field", field, plate.getBoundingClientRect().bottom);
  return problems;
}

/** Whether the keyboard has left less room, and the page has followed. */
export function hasRoomForKeyboard(): boolean {
  return document.documentElement.style.getPropertyValue("--viewport-height") !== "";
}
