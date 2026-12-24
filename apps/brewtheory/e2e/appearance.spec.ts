import { expect, test, type Page } from "@playwright/test";

/** The page's text and background as brightness, from 0 (black) to 255 (white). */
function brightness(page: Page): Promise<{ text: number; background: number }> {
  return page.evaluate(() => {
    const mean = (color: string) => {
      const channels = (color.match(/\d+/g) ?? []).slice(0, 3).map(Number);
      return channels.reduce((sum, channel) => sum + channel, 0) / channels.length;
    };
    const style = getComputedStyle(document.body);
    return { text: mean(style.color), background: mean(style.backgroundColor) };
  });
}

test("follows the system between light and dark without a reload (SPEC-0002 AC-27)", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "BrewTheory" })).toBeVisible();
  let reloads = 0;
  page.on("framenavigated", () => (reloads += 1));

  const light = await brightness(page);
  expect(light.background).toBeGreaterThan(200);
  expect(light.text).toBeLessThan(60);

  await page.emulateMedia({ colorScheme: "dark" });
  const dark = await brightness(page);
  expect(dark.background).toBeLessThan(60);
  expect(dark.text).toBeGreaterThan(200);

  await page.emulateMedia({ colorScheme: "light" });
  expect(await brightness(page)).toEqual(light);
  expect(reloads).toBe(0);
});

test("uses the bundled fonts", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "BrewTheory" })).toBeVisible();

  // Loading each face proves that its file is in the build and is a font the browser accepts.
  const statuses = await page.evaluate(async () => {
    const faces = [...document.fonts];
    await Promise.allSettled(faces.map((face) => face.load()));
    return faces.map((face) => `${face.family.replaceAll('"', "")} ${face.weight}: ${face.status}`).sort();
  });
  expect(statuses).toEqual([
    "Barlow 400: loaded",
    "Barlow 600: loaded",
    "Barlow Condensed 500: loaded",
    "Barlow Condensed 600: loaded",
  ]);
  await expect(page.locator("body")).toHaveCSS("font-family", /^"?Barlow"?,/);
});
