import { expect, test, type Page } from "@playwright/test";
import { expectErgonomic } from "./ergonomics";

// Every screen and state, against SPEC-0002's ergonomics criteria (AC-19 to AC-23). Add new ones here.

const heading = (page: Page, name: string) => page.getByRole("heading", { name, exact: true, level: 1 });

test("home", async ({ page }) => {
  await page.goto("/");
  await expect(heading(page, "BrewTheory")).toBeVisible();
  await expectErgonomic(page, "home");
});

test("a calculator", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await expect(heading(page, "Reference A")).toBeVisible();
  await expectErgonomic(page, "Reference A");
});

test.describe("the screen area", () => {
  // Too low for all of home.
  test.use({ viewport: { width: 360, height: 240 } });

  const scrolled = (page: Page) => page.evaluate(() => document.body.scrollTop);

  test("scrolls with the keyboard before anything has focus", async ({ page }) => {
    await page.goto("/");
    await expect(heading(page, "BrewTheory")).toBeVisible();
    await page.keyboard.press("PageDown");
    await expect.poll(() => scrolled(page)).toBeGreaterThan(0);
  });

  test("starts each screen at the top", async ({ page }) => {
    await page.goto("/");
    await page.getByRole("button", { name: "Reference B" }).click();
    await expect(heading(page, "Reference B")).toBeVisible();
    await page.goBack();
    await expect(heading(page, "BrewTheory")).toBeInViewport({ ratio: 1 });
    expect(await scrolled(page)).toBe(0);
  });

  test("fills the window, or what the keyboard leaves of it", async ({ page }) => {
    await page.goto("/");
    await expect(heading(page, "BrewTheory")).toBeVisible();
    const box = () => page.locator("body").evaluate((body) => body.getBoundingClientRect().toJSON() as DOMRect);
    expect(await box()).toMatchObject({ x: 0, y: 0, width: 360, height: 240 });
    // Playwright has no on-screen keyboard, so this sets what display.ts would. Its own test covers when it does.
    await page.evaluate(() => {
      document.documentElement.style.setProperty("--viewport-top", "20px");
      document.documentElement.style.setProperty("--viewport-height", "150px");
    });
    expect(await box()).toMatchObject({ y: 20, height: 150 });
  });
});

test("only iOS takes its text size from the system font", async ({ page }) => {
  // On macOS that font is 13 px, which would shrink the whole app (SPEC-0002 R-28).
  await page.goto("/");
  await expect(page.locator("html")).toHaveCSS("font-size", "16px");
  await expect(page.locator("html")).toHaveAttribute("style", /--text-scale: 1;/);
});
