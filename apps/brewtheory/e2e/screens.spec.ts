import { expect, test, type Page } from "@playwright/test";
import { expectErgonomic } from "./ergonomics";
import { useGentleModel } from "./models";

// Every screen and state, against SPEC-0002's ergonomics criteria (AC-19 to AC-23, AC-28). Add new ones here.

const heading = (page: Page, name: string) => page.getByRole("heading", { name, exact: true, level: 1 });

test("home", async ({ page }) => {
  test.slow();
  await page.goto("/");
  await expect(heading(page, "BrewTheory")).toBeVisible();
  await expectErgonomic(page, "home");
});

test.describe("a calculator", () => {
  // Each state is checked in every size and appearance, twice with axe.
  test.slow();

  // The mock has no answer for 1.2, so that command fails.
  const STATES = {
    empty: null,
    "a result": "1.050",
    "a warning": "1.140",
    "a value below the scale": "0.970",
    "an error": "1.350",
    "a failed command": "1.2",
  };
  for (const [state, gravity] of Object.entries(STATES)) {
    test(`with ${state}`, async ({ page }) => {
      await page.goto("/calculators/reference_a");
      if (gravity === null) await expect(page.getByText("Enter gravity").first()).toBeVisible();
      else await page.getByRole("textbox", { name: "Gravity" }).fill(gravity);
      if (state === "a warning") await expect(page.getByRole("img", { name: "Warning" })).toHaveCount(2);
      if (state === "a value below the scale") await expect(page.locator("[data-marker=below]")).toHaveCount(1);
      if (state === "an error" || state === "a failed command") {
        await expect(page.getByRole("img", { name: "Error" })).toHaveCount(1);
      }
      await expectErgonomic(page, `Reference A with ${state}`);
    });
  }
});

test("a calculator with one result blocked", async ({ page }) => {
  test.slow();
  await page.goto("/calculators/reference_a");
  await page.getByRole("textbox", { name: "Gravity" }).fill("1.050");
  await page.getByRole("textbox", { name: "Volume" }).fill("-1");
  await expect(page.getByText("Check volume").first()).toBeVisible();
  await expectErgonomic(page, "Reference A with one result blocked");
});

test("a calculator without a scale", async ({ page }) => {
  test.slow();
  await page.goto("/calculators/reference_b");
  await page.getByRole("textbox", { name: "Gravity" }).fill("1.140");
  await expect(page.getByRole("img", { name: "Warning" })).toBeVisible();
  await expectErgonomic(page, "Reference B with a warning");
});

test("a calculator after Clear", async ({ page }) => {
  test.slow();
  await page.goto("/calculators/reference_a");
  await page.getByRole("textbox", { name: "Gravity" }).fill("1.050");
  await page.getByRole("button", { name: "Clear" }).click();
  await expect(page.getByRole("button", { name: "Undo" })).toBeVisible();
  await expectErgonomic(page, "Reference A after Clear");
});

test("a calculator with an untested region", async ({ page }) => {
  test.slow();
  await useGentleModel(page);
  await page.goto("/calculators/reference_a");
  await page.getByRole("textbox", { name: "Gravity" }).fill("1.140");
  await expect(page.locator("[data-untested]")).toHaveCount(2);
  await expectErgonomic(page, "Reference A with an untested region");
});

test("the formula detail", async ({ page }) => {
  test.slow();
  await page.goto("/calculators/reference_a");
  await page.getByRole("textbox", { name: "Gravity" }).fill("1.140");
  await page.getByRole("button", { name: "How is this calculated? Test temperature" }).click();
  await page.getByRole("radio", { name: "Gentle test model" }).check();
  await expect(page.getByRole("button", { name: "Use this model by default" })).toBeVisible();
  await expectErgonomic(page, "the formula detail, with a warning and another model");
  await page.getByRole("button", { name: "Use this model by default" }).click();
  await expect(page.getByRole("button", { name: "Reset to recommended model" })).toBeVisible();
  await expectErgonomic(page, "the formula detail, with a default model");
});

test("the formula detail without a result", async ({ page }) => {
  test.slow();
  await page.goto("/calculators/reference_a");
  await page.getByRole("textbox", { name: "Gravity" }).fill("1.350");
  await expect(page.getByRole("img", { name: "Error" })).toHaveCount(1);
  await page.getByRole("button", { name: "How is this calculated? Test temperature" }).click();
  await expect(page.getByRole("dialog")).toContainText("Check gravity");
  await expectErgonomic(page, "the formula detail without a result");
});

test("a conversion's formula detail", async ({ page }) => {
  test.slow();
  await page.goto("/calculators/reference_a");
  await page.getByRole("button", { name: "How is this calculated? Gravity in °P" }).click();
  await expect(page.getByRole("heading", { name: "Source" })).toBeVisible();
  await expectErgonomic(page, "a conversion's formula detail");
});

test("Units, and the sheet for a quantity", async ({ page }) => {
  test.slow();
  await page.goto("/units");
  await expect(heading(page, "Units")).toBeVisible();
  await expectErgonomic(page, "Units");
  await page.getByRole("button", { name: "SG, unit of Gravity" }).click();
  await page.getByRole("radio", { name: "°P" }).click();
  await expect(page.getByRole("button", { name: "Use the US default" })).toBeVisible();
  await expectErgonomic(page, "the unit of a quantity");
  await page.getByRole("button", { name: "Close" }).click();
  await expect(page.getByRole("dialog")).toBeHidden();
  await expectErgonomic(page, "Units, with a chosen unit");
});

test.describe("About", () => {
  // Its list has about 300 rows, and the checks compare each with every other.
  test.describe.configure({ timeout: 180_000 });

  test("with its list", async ({ page }) => {
    await page.goto("/about");
    await expect(heading(page, "About")).toBeVisible();
    await expectErgonomic(page, "About");
  });

  test("with a license open", async ({ page }) => {
    await page.goto("/about");
    await page.getByRole("button", { name: /^Barlow/ }).click();
    await expect(page.getByRole("dialog")).toBeVisible();
    await expectErgonomic(page, "a license");
  });
});

test("the unit of a field", async ({ page }) => {
  test.slow();
  await page.goto("/calculators/reference_a");
  await page.getByRole("textbox", { name: "Gravity" }).fill("1.050");
  await page.getByRole("button", { name: "SG, unit of Gravity" }).click();
  await page.getByRole("radio", { name: "°P" }).click();
  await expect(page.getByRole("button", { name: "Use °P by default" })).toBeVisible();
  await expectErgonomic(page, "the unit of a field");
});

test("the unit of a result", async ({ page }) => {
  test.slow();
  await page.goto("/calculators/reference_a");
  await page.getByRole("textbox", { name: "Gravity" }).fill("1.050");
  await page.getByRole("button", { name: "°F, unit of Test temperature" }).click();
  await page.getByRole("radio", { name: "°C" }).click();
  await expect(page.getByRole("button", { name: "Use °C by default" })).toBeVisible();
  await expectErgonomic(page, "the unit of a result");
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
