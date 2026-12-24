import { expect, test, type Page } from "@playwright/test";

// The update page for webviews below the browser baseline (ADR-0010 Decision 4, PLAN-0004 T3).
const updatePage = (page: Page) => page.getByRole("heading", { name: "BrewTheory needs a newer web view" });

test("a webview at the baseline shows the app, not the update page", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "BrewTheory", exact: true })).toBeVisible();
  await expect(updatePage(page)).toBeHidden();
});

const missingFeatures = {
  "before Chrome 111": () => {
    CSS.supports = () => false;
  },
  "before Safari 16.4": () => {
    // It is an accessor on the prototype of Document or of what Document inherits from.
    for (
      let proto = Document.prototype as object | null;
      proto !== null;
      proto = Object.getPrototypeOf(proto) as object
    ) {
      Reflect.deleteProperty(proto, "adoptedStyleSheets");
    }
  },
};

for (const [name, removeFeature] of Object.entries(missingFeatures)) {
  test(`a webview from ${name} shows only the update page`, async ({ page }) => {
    await page.addInitScript(removeFeature);
    await page.goto("/");
    await expect(updatePage(page)).toBeVisible();
    await expect(page.locator("#root")).toBeHidden();
  });
}

test("the update page doesn't need the app's own code", async ({ page }) => {
  await page.addInitScript(missingFeatures["before Chrome 111"]);
  // Stands in for a webview that can't parse the bundle.
  await page.route("**/assets/*.js", (route) => route.abort());
  await page.goto("/");
  await expect(updatePage(page)).toBeVisible();
});
