import { expect, test, type Page } from "@playwright/test";

const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const field = (page: Page, name: string) => page.getByRole("textbox", { name, exact: true });
const result = (page: Page, name: string) => page.getByRole("group", { name, exact: true });
const heading = (page: Page, name: string) => page.getByRole("heading", { name, exact: true, level: 1 });
const radio = (page: Page, name: string) => page.getByRole("radio", { name, exact: true });
/** The button that switches the unit of a field, a result, or a quantity. */
const unitOf = (page: Page, of: string) => page.getByRole("button", { name: new RegExp(`, unit of ${of}$`) });

/** Switches a unit in its sheet, and closes that. */
async function switchUnit(page: Page, of: string, unit: string) {
  await unitOf(page, of).click();
  // The radio follows the core's answer, which `check` wouldn't wait for.
  await radio(page, unit).click();
  await expect(radio(page, unit)).toBeChecked();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(unitOf(page, of)).toHaveText(unit);
}

async function chooseSystem(page: Page, system: string) {
  await radio(page, system).click();
  await expect(radio(page, system)).toBeChecked();
}

/** Opens the app as a brewer who has stored these preferences. A reload keeps what changed since. */
const usePreferences = (page: Page, system: string) =>
  page.addInitScript((stored) => {
    // MOCK_STORAGE_KEY in the mock client.
    const key = "brewtheory.mock.preferences";
    if (localStorage.getItem(key) === null) {
      localStorage.setItem(key, JSON.stringify({ version: 1, system: stored, overrides: {} }));
    }
  }, system);

test("Units is one tap from home and from a calculator, and leads back (SPEC-0002 AC-4)", async ({ page }) => {
  await page.goto("/");
  await button(page, "Units").click();
  await expect(heading(page, "Units")).toBeFocused();
  await expect(page).toHaveTitle("Units · BrewTheory");
  await button(page, "Back").click();
  await expect(heading(page, "BrewTheory")).toBeFocused();

  await button(page, "Reference A").click();
  await field(page, "Gravity").fill("1.050");
  await expect(result(page, "Test temperature")).toContainText("158.0 °F");
  for (const back of [() => button(page, "Back").click(), () => page.goBack()]) {
    await button(page, "Units").click();
    await expect(heading(page, "Units")).toBeVisible();
    await back();
    await expect(heading(page, "Reference A")).toBeVisible();
    await expect(field(page, "Gravity")).toHaveValue("1.050");
    await expect(result(page, "Test temperature")).toContainText("158.0 °F");
  }
});

test("a change of the preferences redisplays the same quantities (SPEC-0001 AC-24, SPEC-0002 AC-37)", async ({
  page,
}) => {
  await page.goto("/calculators/reference_a");
  await field(page, "Gravity").fill("1.050");
  await expect(result(page, "Test temperature")).toContainText("158.0 °F");
  await button(page, "Units").click();
  await chooseSystem(page, "Metric");
  await button(page, "Back").click();
  await expect(field(page, "Gravity")).toHaveValue("1.050");
  await expect(field(page, "Volume")).toHaveValue("20.00");
  await expect(result(page, "Test temperature")).toContainText("70.0 °C");
  await expect(page.locator("[data-scale]")).toContainText("100");

  await button(page, "Units").click();
  await chooseSystem(page, "US");
  await switchUnit(page, "Gravity", "°P");
  await button(page, "Back").click();
  await expect(field(page, "Gravity")).toHaveValue("12.4");
  await expect(result(page, "Test temperature")).toContainText("158.0 °F");
});

test("a typed volume stays the same volume in another system (SPEC-0001 AC-24)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page, "Volume").fill("5");
  await button(page, "Units").click();
  await chooseSystem(page, "Metric");
  await button(page, "Back").click();
  await expect(field(page, "Volume")).toHaveValue("18.93");
  await expect(unitOf(page, "Volume")).toHaveText("L");
});

test("chosen units survive a change of system, until they are reset (SPEC-0001 AC-21, AC-22)", async ({ page }) => {
  await page.goto("/units");
  await expect(unitOf(page, "Batch volume")).toHaveText("gal");
  await switchUnit(page, "Gravity", "°P");
  await switchUnit(page, "Color", "EBC");
  await chooseSystem(page, "Metric");
  await expect(unitOf(page, "Batch volume")).toHaveText("L");
  await chooseSystem(page, "US");
  await expect(unitOf(page, "Batch volume")).toHaveText("gal");
  await expect(page.getByText("Your choice")).toHaveCount(2);

  await page.reload();
  await expect(unitOf(page, "Gravity")).toHaveText("°P");
  await expect(unitOf(page, "Color")).toHaveText("EBC");
  await button(page, "Reset to US defaults").click();
  await expect(unitOf(page, "Gravity")).toHaveText("SG");
  await expect(unitOf(page, "Color")).toHaveText("SRM");
  await expect(page.getByText("Everything is in its usual US unit.")).toBeFocused();
});

test("a field's unit switches there and back, for now or by default (SPEC-0001 AC-23, AC-31)", async ({ page }) => {
  await usePreferences(page, "metric");
  await page.goto("/calculators/reference_a");
  await field(page, "Volume").fill("18.93");
  await switchUnit(page, "Volume", "gal");
  await expect(unitOf(page, "Volume")).toBeFocused();
  await expect(field(page, "Volume")).toHaveValue("5.00");
  await switchUnit(page, "Volume", "L");
  await expect(field(page, "Volume")).toHaveValue("18.93");

  // For now: it is gone after a restart.
  await switchUnit(page, "Volume", "gal");
  await page.reload();
  await expect(unitOf(page, "Volume")).toHaveText("L");

  await field(page, "Volume").fill("18.93");
  await unitOf(page, "Volume").click();
  await radio(page, "gal").click();
  await button(page, "Use gal by default").click();
  await expect(page.getByText("gal is your unit for batch volume.")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(field(page, "Volume")).toHaveValue("5.00");
  await button(page, "Units").click();
  await expect(unitOf(page, "Batch volume")).toHaveText("gal");
  await page.reload();
  await expect(unitOf(page, "Batch volume")).toHaveText("gal");
  await button(page, "Back").click();
  await expect(unitOf(page, "Volume")).toHaveText("gal");
});

test("a result's unit changes its scale (SPEC-0002 AC-37)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page, "Gravity").fill("1.050");
  const numbers = page.locator("[data-scale] > :last-child > *");
  await expect(numbers.first()).toHaveText("30");
  await switchUnit(page, "Test temperature", "°C");
  await expect(result(page, "Test temperature")).toContainText("70.0 °C");
  await expect(numbers.first()).toHaveText("0");
  await expect(numbers.last()).toHaveText("100");
  await switchUnit(page, "Test temperature", "°F");
  await expect(result(page, "Test temperature")).toContainText("158.0 °F");
  await expect(numbers.last()).toHaveText("210");
});

test("units need no network (SPEC-0001 AC-28)", async ({ page, baseURL }) => {
  const appOrigin = new URL(baseURL ?? "").origin;
  const foreign: string[] = [];
  // The app's own files come from the test server. In the native app they are local.
  await page.route(
    (url) => url.origin !== appOrigin,
    (route) => {
      foreign.push(route.request().url());
      return route.abort();
    },
  );
  await page.goto("/units");
  await expect(heading(page, "Units")).toBeVisible();
  // The browser fetches the fonts once the text that uses them is on the page.
  await page.evaluate(() => document.fonts.ready.then(() => undefined));
  const requests: string[] = [];
  page.on("request", (request) => requests.push(request.url()));
  await switchUnit(page, "Gravity", "°P");
  await chooseSystem(page, "Metric");
  expect(requests).toEqual([]);
  await page.reload();
  await expect(unitOf(page, "Gravity")).toHaveText("°P");
  await expect(radio(page, "Metric")).toBeChecked();
  expect(foreign).toEqual([]);
});

test.describe("on a German device", () => {
  test.use({ locale: "de-DE" });

  test("numbers have a comma, in every unit (SPEC-0001 AC-29)", async ({ page }) => {
    await page.goto("/calculators/reference_a");
    await expect(field(page, "Volume")).toHaveValue("20,00");
    await expect(unitOf(page, "Volume")).toHaveText("L");
    await field(page, "Gravity").fill("1,050");
    await expect(result(page, "Test temperature")).toContainText("70,0 °C");
    await switchUnit(page, "Gravity", "°P");
    await expect(field(page, "Gravity")).toHaveValue("12,4");
  });
});
