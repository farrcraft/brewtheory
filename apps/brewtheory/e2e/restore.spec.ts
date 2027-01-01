import { expect, test, type Page } from "@playwright/test";

const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const field = (page: Page, name: string) => page.getByRole("textbox", { name, exact: true });
const plate = (page: Page) => page.getByRole("group", { name: "Test temperature", exact: true });
const radio = (page: Page, name: string) => page.getByRole("radio", { name, exact: true });

/** Starts the app with this stored, only the first time. MOCK_CALCULATORS_KEY in the mock client. */
const store = (page: Page, text: string) =>
  page.addInitScript((stored) => {
    const key = "brewtheory.mock.calculators";
    if (localStorage.getItem(key) === null) localStorage.setItem(key, stored);
  }, text);

test("inputs survive a reload right after a keystroke (SPEC-0002 AC-31)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page, "Volume").fill("");
  await field(page, "Gravity").fill("1.050");
  // Nothing is awaited in between that would give a save more time.
  await page.reload();
  await expect(field(page, "Gravity")).toHaveValue("1.050");
  // Emptied, so not back at its default.
  await expect(field(page, "Volume")).toHaveValue("");
  await expect(plate(page)).toContainText("Enter volume");
});

test("switches last until the app restarts, and the inputs longer (SPEC-0002 AC-13)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page, "Gravity").fill("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  await button(page, "SG, unit of Gravity").click();
  await radio(page, "°P").click();
  await expect(radio(page, "°P")).toBeChecked();
  await button(page, "Close").click();
  await expect(field(page, "Gravity")).toHaveValue("12.4");
  await button(page, "How is this calculated? Test temperature").click();
  await radio(page, "Gentle test model").click();
  await button(page, "Close").click();
  await expect(plate(page)).toContainText("113.0 °F");

  await button(page, "Home").click();
  await button(page, "Reference A").click();
  await expect(field(page, "Gravity")).toHaveValue("12.4");
  await expect(button(page, "°P, unit of Gravity")).toBeVisible();
  await expect(plate(page)).toContainText("Model: Gentle test model");

  await page.reload();
  await expect(field(page, "Gravity")).toHaveValue("1.050");
  await expect(button(page, "SG, unit of Gravity")).toBeVisible();
  await expect(plate(page)).toContainText("Model: Steep test model");
  await expect(plate(page)).toContainText("158.0 °F");
});

test("Clear empties the inputs, and Undo brings them back (SPEC-0002 AC-12)", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await page.goto("/calculators/reference_a");
  await field(page, "Gravity").fill("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  await button(page, "Clear").click();
  await expect(plate(page)).toContainText("Enter gravity");
  await expect(field(page, "Gravity")).toHaveValue("");
  await expect(button(page, "Undo")).toBeInViewport({ ratio: 1 });
  await button(page, "Undo").click();
  await expect(field(page, "Gravity")).toHaveValue("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  await expect(button(page, "Clear")).toBeFocused();

  // What was cleared doesn't come back by itself.
  await button(page, "Clear").click();
  await expect(plate(page)).toContainText("Enter gravity");
  await page.reload();
  await expect(plate(page)).toContainText("Enter gravity");
  await expect(field(page, "Gravity")).toHaveValue("");
});

test("Undo keeps the quantity after a change of units (SPEC-0002 AC-12, SPEC-0001 AC-24)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page, "Gravity").fill("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  await button(page, "Clear").click();
  await button(page, "Units").click();
  // The calculator has a button of the same name, and stays until Units has loaded.
  await expect(page.getByRole("heading", { name: "Units", level: 1 })).toBeVisible();
  await button(page, "SG, unit of Gravity").click();
  await radio(page, "°P").click();
  await expect(radio(page, "°P")).toBeChecked();
  await button(page, "Close").click();
  await button(page, "Back").click();
  await button(page, "Undo").click();
  // Not "1.050", which would now be °P.
  await expect(field(page, "Gravity")).toHaveValue("12.4");
  await expect(plate(page)).toContainText("158.0 °F");
});

test("a calculator starts empty when its stored state is corrupt (SPEC-0002 AC-32)", async ({ page }) => {
  await store(page, "{ not JSON");
  await page.goto("/calculators/reference_a");
  await expect(plate(page)).toContainText("Enter gravity");
  await expect(field(page, "Volume")).toHaveValue("5.28");
  await field(page, "Gravity").fill("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  await page.reload();
  await expect(field(page, "Gravity")).toHaveValue("1.050");
});

test("a stored input outside the limits keeps its value and shows its error (SPEC-0002 AC-32)", async ({ page }) => {
  const inputs = { gravity: { value: 1.35, unit: "sg" } };
  await store(page, JSON.stringify({ reference_a: { inputs, models: {} } }));
  await page.goto("/calculators/reference_a");
  await expect(field(page, "Gravity")).toHaveValue("1.350");
  await expect(page.getByText(/^Gravity must be between/)).toBeVisible();
  await expect(plate(page)).toContainText("Check gravity");
});
