import { expect, test, type Page } from "@playwright/test";

const field = (page: Page) => page.getByRole("textbox", { name: "Gravity", exact: true });
const plate = (page: Page) => page.getByRole("group", { name: "Test temperature", exact: true });
const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const how = (page: Page) => button(page, "How is this calculated? Test temperature");
const sheet = (page: Page) => page.getByRole("dialog", { name: "How is this calculated?" });
const model = (page: Page, name: string) => sheet(page).getByRole("radio", { name });

async function openDetail(page: Page) {
  await page.goto("/calculators/reference_a");
  await field(page).fill("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  await how(page).click();
  await expect(sheet(page)).toBeVisible();
}

test("each way to close the formula detail leads back to the same calculator (SPEC-0002 AC-10)", async ({ page }) => {
  await openDetail(page);
  const closings = [
    () => page.goBack(),
    () => page.keyboard.press("Escape"),
    () => sheet(page).getByRole("button", { name: "Close" }).click(),
  ];
  for (const close of closings) {
    if (!(await sheet(page).isVisible())) await how(page).click();
    await expect(sheet(page)).toContainText("T = V + 1000 × (SG − 1)");
    await close();
    await expect(sheet(page)).toBeHidden();
    await expect(how(page)).toBeFocused();
    await expect(field(page)).toHaveValue("1.050");
    await expect(plate(page)).toContainText("158.0 °F");
  }
});

test("a unit conversion shows its source and range (SPEC-0002 AC-11, SPEC-0001 AC-17)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await button(page, "How is this calculated? Gravity in °P").click();
  await expect(sheet(page)).toContainText("Buhl, J.");
  await expect(sheet(page)).toContainText("Gravity: 1.000 to 1.129");
  await expect(sheet(page).getByRole("radio")).toHaveCount(0);
});

test("another model lasts until the app restarts (SPEC-0002 AC-13, AC-16, AC-17)", async ({ page }) => {
  await openDetail(page);
  await model(page, "Gentle test model").check();
  await expect(sheet(page)).toContainText("T = V + 500 × (SG − 1)");
  await expect(sheet(page)).toContainText("Test temperature: 113.0 °F");
  await page.goBack();
  await expect(plate(page)).toContainText("Model: Gentle test model");
  await expect(page.getByRole("radio")).toHaveCount(0);

  await button(page, "Home").click();
  await button(page, "Reference A").click();
  await expect(plate(page)).toContainText("113.0 °F");

  await page.reload();
  await expect(plate(page)).toContainText("Model: Steep test model");
});

test("a default model lasts until it is reset (SPEC-0002 AC-33)", async ({ page }) => {
  await openDetail(page);
  await model(page, "Gentle test model").check();
  await button(page, "Use this model by default").click();
  await expect(page.getByText("This is your default model.")).toBeFocused();
  // The sheet is still open after the restart, because it is in the history entry.
  await page.reload();
  await expect(sheet(page)).toContainText("This is your default model.");
  await expect(model(page, "Gentle test model")).toBeChecked();

  await button(page, "Reset to recommended model").click();
  await expect(model(page, "Steep test model")).toBeChecked();
  await expect(page.getByText("This is the recommended model.")).toBeFocused();
  await page.reload();
  await expect(plate(page)).toContainText("Model: Steep test model");
  await expect(model(page, "Steep test model")).toBeChecked();
});

test("the keyboard scrolls a detail that has only text", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 400 });
  await page.goto("/calculators/reference_a");
  await button(page, "How is this calculated? Gravity in °P").click();
  await expect(sheet(page)).toBeVisible();
  const body = sheet(page).getByRole("region", { name: "How is this calculated?" });
  await body.focus();
  await page.keyboard.press("End");
  await expect.poll(() => body.evaluate(({ scrollTop }) => scrollTop)).toBeGreaterThan(0);
});

test("the keyboard opens the detail and switches the model (SPEC-0002 AC-24)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page).fill("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  await how(page).focus();
  await page.keyboard.press("Enter");
  await expect(sheet(page)).toBeVisible();
  await model(page, "Steep test model").focus();
  await page.keyboard.press("ArrowDown");
  await expect(model(page, "Gentle test model")).toBeFocused();
  await expect(sheet(page)).toContainText("113.0 °F");
  await page.keyboard.press("Escape");
  await expect(how(page)).toBeFocused();
});
