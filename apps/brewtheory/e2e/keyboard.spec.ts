import { expect, test, type Locator, type Page } from "@playwright/test";

const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const field = (page: Page, name: string) => page.getByRole("textbox", { name, exact: true });
const heading = (page: Page, name: string) => page.getByRole("heading", { name, exact: true, level: 1 });
const plate = (page: Page) => page.getByRole("group", { name: "Test temperature", exact: true });
const radio = (page: Page, name: string) => page.getByRole("radio", { name, exact: true });

/** What is wrong with how the focus shows, or `null`. This function runs in the browser. */
function focusProblem(): string | null {
  const focused = document.activeElement;
  // Past the last control, focus leaves the page for a moment.
  if (focused === null || focused === document.body || focused === document.documentElement) return null;
  const name = `${focused.tagName} "${focused.getAttribute("aria-label") ?? focused.textContent}"`;
  // A radio's ring goes around its row.
  const ringed = [focused, focused.closest("label")].some((element) => {
    if (element === null) return false;
    const { outlineStyle, outlineWidth } = getComputedStyle(element);
    return outlineStyle === "solid" && parseFloat(outlineWidth) >= 3;
  });
  if (!ringed) return `${name} has no focus ring`;
  const { left, right, top, bottom } = focused.getBoundingClientRect();
  const onTop = document.elementFromPoint((left + right) / 2, (top + bottom) / 2);
  return focused.contains(onTop) ? null : `${name} is out of sight`;
}

/** Presses Tab until `target` has focus. Wherever focus stops on the way, it has to be visible. */
async function tabTo(page: Page, target: Locator, key: "Tab" | "Shift+Tab" = "Tab") {
  await expect(target).toBeVisible();
  for (let presses = 0; presses < 30; presses++) {
    await page.keyboard.press(key);
    await expect.poll(() => page.evaluate(focusProblem)).toBeNull();
    if (await target.evaluate((element) => element === document.activeElement)) return;
  }
  throw new Error(`${key} never reached ${target.toString()}`);
}

async function press(page: Page, target: Locator, key?: "Tab" | "Shift+Tab") {
  await tabTo(page, target, key);
  await page.keyboard.press("Enter");
}

test("a calculator works with the keyboard alone (SPEC-0002 AC-24)", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await press(page, button(page, "Reference A"));
  await expect(heading(page, "Reference A")).toBeFocused();

  // Every input. Tab selects what is in a field, so typing replaces it.
  await tabTo(page, field(page, "Volume"));
  await page.keyboard.type("5");
  await tabTo(page, field(page, "Gravity"));
  await page.keyboard.type("1.050");
  await expect(plate(page)).toContainText("156.1 °F");
  await expect(field(page, "Volume")).toHaveValue("5");

  // A field's unit.
  await press(page, button(page, "SG, unit of Gravity"));
  await tabTo(page, radio(page, "SG"));
  await page.keyboard.press("ArrowDown");
  await expect(radio(page, "°P")).toBeChecked();
  await expect(radio(page, "°P")).toBeFocused();
  expect(await page.evaluate(focusProblem)).toBeNull();
  await page.keyboard.press("Escape");
  await expect(button(page, "°P, unit of Gravity")).toBeFocused();
  await expect(field(page, "Gravity")).toHaveValue("12.4");

  // The formula detail, and another model.
  const how = button(page, "How is this calculated? Test temperature");
  await press(page, how, "Shift+Tab");
  await tabTo(page, radio(page, "Steep test model"));
  await page.keyboard.press("ArrowDown");
  await expect(radio(page, "Gentle test model")).toBeChecked();
  await press(page, button(page, "Close"), "Shift+Tab");
  await expect(how).toBeFocused();
  await expect(plate(page)).toContainText("Model: Gentle test model");
  await expect(plate(page)).toContainText("111.1 °F");

  await press(page, button(page, "Home"), "Shift+Tab");
  await expect(heading(page, "BrewTheory")).toBeFocused();
});

test("Units and About work with the keyboard alone (SPEC-0002 R-22)", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/");
  await press(page, button(page, "Units"));
  await expect(heading(page, "Units")).toBeFocused();
  await tabTo(page, radio(page, "US"));
  await press(page, button(page, "SG, unit of Gravity"));
  await tabTo(page, radio(page, "SG"));
  await page.keyboard.press("ArrowDown");
  await expect(radio(page, "°P")).toBeChecked();
  await page.keyboard.press("Escape");
  await expect(button(page, "°P, unit of Gravity")).toBeFocused();
  await press(page, button(page, "Back"), "Shift+Tab");

  await expect(heading(page, "BrewTheory")).toBeFocused();
  await press(page, button(page, "About"));
  await expect(heading(page, "About")).toBeFocused();
  const license = page.getByRole("button", { name: /^Barlow/ });
  await press(page, license);
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(license).toBeFocused();
  await press(page, button(page, "Back"), "Shift+Tab");
  await expect(heading(page, "BrewTheory")).toBeFocused();
});
