import { expect, test, type Page } from "@playwright/test";

const calculatorOf = (page: Page) => page.getByRole("region", { name: "Gravity to °Plato" });

/** Enters an SG reading and converts it on the spike screen (PLAN-0002 T3). */
async function convert(page: Page, sg: string) {
  await calculatorOf(page).getByLabel("Gravity (SG)").fill(sg);
  await calculatorOf(page).getByRole("button", { name: "Convert" }).click();
}

test("converts SG to °Plato from mock fixtures, offline after the first load", async ({ page, context }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "BrewTheory" })).toBeVisible();
  // The first load includes the fonts, which the browser fetches once the text that uses them is on the page.
  await page.evaluate(async () => {
    await document.fonts.ready;
  });

  // ADR-0002 D1: every conversion below happens with the network gone.
  const failedRequests: string[] = [];
  page.on("requestfailed", (request) => failedRequests.push(request.url()));
  await context.setOffline(true);

  const calculator = calculatorOf(page);
  const result = calculator.getByLabel("Result");

  await convert(page, "1.05");
  await expect(result).toContainText("12.4 °P");
  await expect(result).toContainText("gravity.buhl_2023_eq41");
  await expect(result).not.toContainText("Warnings");

  await convert(page, "1.14");
  await expect(result).toContainText("32.2 °P");
  await expect(result).toContainText("calc.outside_validated_range");

  await convert(page, "1.4");
  await expect(calculator.getByRole("alert")).toHaveText("units.out_of_range");
  await expect(result).toHaveCount(0);

  await convert(page, "1.06");
  await expect(calculator.getByRole("alert")).toHaveText("mock.no_fixture");

  expect(failedRequests).toEqual([]);
});

test.describe("on a German device", () => {
  test.use({ locale: "de-DE" });

  test("shows numbers with a decimal comma", async ({ page }) => {
    // SPEC-0001 AC-29: the locale comes from the browser and reaches the core through load_preferences.
    await page.goto("/");
    await convert(page, "1.14");
    await expect(calculatorOf(page).getByLabel("Result")).toContainText("32,2 °P");
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
});
