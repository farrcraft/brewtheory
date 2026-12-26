import { expect, test, type Page } from "@playwright/test";

const heading = (page: Page, name: string) => page.getByRole("heading", { name, exact: true, level: 1 });
const row = (page: Page, name: string) => page.getByRole("button", { name, exact: true });

const SIZES = { phone: { width: 360, height: 640 }, desktop: { width: 1280, height: 800 } };

for (const [name, viewport] of Object.entries(SIZES)) {
  test(`every calculator opens in one tap and returns home, on a ${name} (SPEC-0002 AC-1 to AC-3)`, async ({
    page,
  }) => {
    await page.setViewportSize(viewport);
    await page.goto("/");
    await expect(page.getByRole("heading", { level: 2 })).toHaveText(["Development"]);
    for (const calculator of ["Reference A", "Reference B"]) {
      await row(page, calculator).click();
      await expect(heading(page, calculator)).toBeFocused();
      await expect(page).toHaveTitle(`${calculator} · BrewTheory`);
      await row(page, "Home").click();
      await expect(heading(page, "BrewTheory")).toBeFocused();

      await row(page, calculator).click();
      await expect(heading(page, calculator)).toBeVisible();
      await page.goBack();
      await expect(heading(page, "BrewTheory")).toBeVisible();
      await expect(page).toHaveTitle("BrewTheory");
    }
  });
}

test("quick repeated clicks count once", async ({ page }) => {
  await page.goto("/");
  await row(page, "Reference A").dblclick();
  await expect(heading(page, "Reference A")).toBeVisible();
  // Going back twice would leave the app.
  await row(page, "Home").dblclick();
  await expect(heading(page, "BrewTheory")).toBeVisible();
});

test("back on home leaves the app", async ({ page }) => {
  await page.goto("/");
  await row(page, "Reference A").click();
  await row(page, "Home").click();
  await expect(heading(page, "BrewTheory")).toBeVisible();
  await page.goBack();
  expect(page.url()).toBe("about:blank");
});

test("a reload keeps the screen, and Home still works", async ({ page }) => {
  await page.goto("/");
  await row(page, "Reference A").click();
  await expect(heading(page, "Reference A")).toBeVisible();
  await page.reload();
  await expect(heading(page, "Reference A")).toBeVisible();
  await row(page, "Home").click();
  await expect(heading(page, "BrewTheory")).toBeVisible();
});

test("a link to a calculator leads home, and an unknown path shows home", async ({ page }) => {
  await page.goto("/calculators/reference_b");
  await expect(heading(page, "Reference B")).toBeVisible();
  await row(page, "Home").click();
  await expect(heading(page, "BrewTheory")).toBeVisible();
  expect(new URL(page.url()).pathname).toBe("/");

  for (const path of ["/calculators/gone", "/nowhere"]) {
    await page.goto(path);
    await expect(row(page, "Reference A")).toBeVisible();
  }
});
