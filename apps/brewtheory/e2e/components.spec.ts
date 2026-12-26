import { expect, test, type Page } from "@playwright/test";
import { GALLERY_URL } from "../playwright.config";

// The shared components on a page of their own (src/test/gallery/). jsdom has no `showModal`, so the sheet is tested here.
test.beforeEach(async ({ page }) => {
  await page.goto(GALLERY_URL);
});

const unitButton = (page: Page) => page.getByRole("button", { name: /unit of Gravity/ });
const slowButton = (page: Page) => page.getByRole("button", { name: "Open slow sheet" });

test("a sheet takes focus, and returns it to the button that opened it", async ({ page }) => {
  const sheet = page.getByRole("dialog", { name: "Unit of Gravity" });
  const closings = [() => sheet.getByRole("button", { name: "Close" }).click(), () => page.keyboard.press("Escape")];
  for (const close of closings) {
    await unitButton(page).click();
    await expect(sheet).toBeVisible();
    expect(await sheet.evaluate((element) => element.contains(document.activeElement))).toBe(true);
    await close();
    await expect(sheet).toBeHidden();
    await expect(unitButton(page)).toBeFocused();
  }
});

test("back closes a sheet, and a second Escape doesn't also leave the page", async ({ page }) => {
  const sheet = page.getByRole("dialog", { name: "Unit of Gravity" });
  await unitButton(page).click();
  await expect(sheet).toBeVisible();
  await page.goBack();
  await expect(sheet).toBeHidden();
  await expect(unitButton(page)).toBeFocused();

  await unitButton(page).click();
  await expect(sheet).toBeVisible();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();
  await expect(unitButton(page)).toBeFocused();
});

test("a choice in a sheet applies while the sheet stays open", async ({ page }) => {
  await unitButton(page).click();
  await page.getByText("°P", { exact: true }).last().click();
  await expect(page.getByRole("radio", { name: "°P" })).toBeChecked();
  // WebKit doesn't focus a radio on click. A keyboard gets there with Tab.
  await page.getByRole("radio", { name: "°P" }).focus();
  await page.keyboard.press("ArrowDown");
  await expect(page.getByRole("radio", { name: "°Bx" })).toBeChecked();
  await page.keyboard.press("Escape");
  await expect(unitButton(page)).toHaveText("°Bx");
});

test("a sheet waits for its owner to close it, and survives a second Escape", async ({ page }) => {
  const sheet = page.getByRole("dialog", { name: "Slow sheet" });
  await slowButton(page).click();
  await page.keyboard.press("Escape");
  // Its owner takes 300 ms, and the sheet doesn't close before that.
  await expect(sheet).toBeVisible();
  await expect(sheet).toBeHidden();
  await expect(slowButton(page)).toBeFocused();

  // Chromium closes the dialog itself on the second one.
  await slowButton(page).click();
  await expect(sheet).toBeVisible();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();
  await expect(slowButton(page)).toBeFocused();
});

test("a sheet is at the bottom of a phone and at the side of a desktop, with Close in reach", async ({ page }) => {
  const sheet = page.getByRole("dialog", { name: "Slow sheet" });
  const close = sheet.getByRole("button", { name: "Close" });

  await page.setViewportSize({ width: 360, height: 640 });
  await slowButton(page).click();
  await page.getByText("Line 40").scrollIntoViewIfNeeded();
  await expect(close).toBeInViewport({ ratio: 1 });
  const phone = await sheet.boundingBox();
  expect(phone).toMatchObject({ x: 0, width: 360 });
  expect((phone?.y ?? 0) + (phone?.height ?? 0)).toBeCloseTo(640, 0);
  expect(phone?.y).toBeGreaterThan(48);

  await page.setViewportSize({ width: 1280, height: 800 });
  await expect(close).toBeInViewport({ ratio: 1 });
  const desktop = await sheet.boundingBox();
  expect(desktop).toMatchObject({ y: 0, height: 800 });
  expect((desktop?.x ?? 0) + (desktop?.width ?? 0)).toBeCloseTo(1280, 0);
  expect(desktop?.x).toBeGreaterThan(640);
});

test("controls are at least 48 px, and fit 320 px at 200 % text", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await unitButton(page).click();
  const sizes = () =>
    page.locator("button, input[type=text], label:has(input)").evaluateAll((controls) =>
      controls.map((control) => {
        const { width, height } = control.getBoundingClientRect();
        return Math.min(width, height);
      }),
    );
  const overflow = () => page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  for (const fontSize of ["100%", "200%"]) {
    await page.evaluate((size) => {
      document.documentElement.style.fontSize = size;
    }, fontSize);
    expect(Math.min(...(await sizes()))).toBeGreaterThanOrEqual(48);
    expect(await overflow()).toBeLessThanOrEqual(0);
  }
});
