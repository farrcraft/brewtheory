import { expect, test, type Page } from "@playwright/test";

const field = (page: Page, name: string) => page.getByRole("textbox", { name, exact: true });
const result = (page: Page, name: string) => page.getByRole("group", { name, exact: true });
const box = async (page: Page, name: string) => {
  const found = await result(page, name).boundingBox();
  if (found === null) throw new Error(`${name} isn't on the page`);
  return found;
};

/** Whether the plate is on top of a field's label, which is above the field. */
const plateCovers = (page: Page, name: string) =>
  page.evaluate(
    ([label]) => {
      const labels = [...document.querySelectorAll("label")];
      const top = labels.find(({ textContent }) => textContent === label)?.getBoundingClientRect().top ?? 0;
      const plate = document.querySelector("[data-primary-result]")?.closest("[role=group]")?.getBoundingClientRect();
      return top < (plate?.bottom ?? Infinity);
    },
    [name],
  );

test("results follow each key, on both reference calculators (SPEC-0002 AC-6, AC-7, SPEC-0001 AC-19)", async ({
  page,
}) => {
  const shown: (string | null)[] = [];
  for (const [id, primary] of [
    ["reference_a", "Test temperature"],
    ["reference_b", "Gravity in °P"],
  ] as const) {
    await page.goto(`/calculators/${id}`);
    await expect(result(page, primary)).toContainText("Enter gravity");
    await expect(result(page, primary).getByRole("paragraph").first()).not.toContainText(/\d/);
    await field(page, "Gravity").press("1");
    await expect(result(page, "Gravity in °P")).toContainText("0.0 °P");
    await field(page, "Gravity").pressSequentially(".050");
    await expect(result(page, "Gravity in °P")).toContainText("12.4 °P");
    await expect(field(page, "Gravity")).toBeFocused();
    shown.push(await result(page, "Gravity in °P").getByRole("paragraph").first().textContent());
  }
  expect(shown).toEqual(["12.4 °P", "12.4 °P"]);
});

test("an invalid input removes only the results that need it (SPEC-0002 AC-8, SPEC-0001 AC-14, AC-15)", async ({
  page,
}) => {
  await page.goto("/calculators/reference_a");
  await field(page, "Gravity").fill("1.050");
  await expect(result(page, "Test temperature")).toContainText("158.0 °F");

  await field(page, "Volume").fill("-1");
  await expect(field(page, "Volume")).toHaveAttribute("aria-invalid", "true");
  await expect(page.getByText(/^Volume must be at least 0\.00 gal/)).toBeVisible();
  await expect(result(page, "Test temperature")).toContainText("Check volume");
  await expect(result(page, "Test temperature")).not.toContainText("158");
  await expect(result(page, "Gravity in °P")).toContainText("12.4 °P");

  await page.getByRole("button", { name: "Clear" }).click();
  await field(page, "Gravity").fill("1.05");
  await expect(result(page, "Gravity in °P")).toContainText("12.4 °P");
  await field(page, "Gravity").fill("1.0.5");
  await expect(page.getByText("Enter a number for Gravity")).toBeVisible();
  await expect(result(page, "Gravity in °P")).toContainText("Check gravity");
  await expect(result(page, "Gravity in °P")).not.toContainText("12.4");
});

test("a warning is next to a result that stands (SPEC-0002 AC-9)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page, "Gravity").fill("1.140");
  await expect(result(page, "Test temperature")).toContainText("320.0 °F");
  const warning = page.getByText("Gravity is outside 1.000 to 1.129, the range this model was tested on.").first();
  await expect(warning).toBeVisible();
  const plate = await box(page, "Test temperature");
  const below = ((await warning.boundingBox())?.y ?? 0) - (plate.y + plate.height);
  expect(below).toBeGreaterThan(0);
  expect(below).toBeLessThan(48);
});

test("on a phone, the primary result is in view at once and stays while typing (SPEC-0002 AC-22)", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await page.goto("/calculators/reference_a");
  await expect(result(page, "Test temperature")).toBeInViewport({ ratio: 1 });
  const opened = await box(page, "Test temperature");

  // The fields don't move when the value appears.
  await field(page, "Gravity").fill("1.050");
  await expect(result(page, "Test temperature")).toContainText("158.0 °F");
  expect((await box(page, "Test temperature")).height).toBeCloseTo(opened.height, 0);

  // What a keyboard leaves of a small phone. display.ts sets these.
  await page.evaluate(() => {
    document.documentElement.style.setProperty("--viewport-height", "333px");
  });
  // Less than half of it, scale included.
  await expect.poll(async () => (await box(page, "Test temperature")).height).toBeLessThan(150);
  await field(page, "Volume").focus();
  for (const name of ["Gravity", "Volume"]) {
    // Past the first field's unit button.
    for (let presses = 0; presses < 2; presses++) await page.keyboard.press(name === "Gravity" ? "Tab" : "Shift+Tab");
    await expect(field(page, name)).toBeFocused();
    // WebKit doesn't scroll for the last few pixels.
    await expect(field(page, name)).toBeInViewport({ ratio: 0.9 });
    await expect(result(page, "Test temperature")).toBeInViewport({ ratio: 1 });
    expect(await plateCovers(page, name)).toBe(false);
  }
});

test("the primary result stays in view above any keyboard (SPEC-0002 R-26)", async ({ page }) => {
  await page.setViewportSize({ width: 411, height: 923 });
  await page.goto("/calculators/reference_a");
  await expect(result(page, "Test temperature")).toContainText("Enter gravity");
  // What keyboards leave of phones from small to large. A Pixel 9's leaves 576 px, where the plate once neither shrank nor stuck.
  for (const height of [333, 436, 500, 576, 620, 660]) {
    await page.evaluate((left) => {
      document.documentElement.style.setProperty("--viewport-height", `${String(left)}px`);
    }, height);
    await field(page, "Volume").focus();
    await field(page, "Gravity").focus();
    await expect(page.locator("[data-sticks]"), `with ${String(height)} px`).toHaveCount(1);
    await expect(result(page, "Test temperature")).toBeInViewport({ ratio: 1 });
    await expect(field(page, "Gravity")).toBeInViewport({ ratio: 0.9 });
  }
});

test("on desktop, the inputs are on the left of the results", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/calculators/reference_a");
  const plate = await box(page, "Test temperature");
  const volume = await field(page, "Volume").boundingBox();
  expect((volume?.x ?? Infinity) + (volume?.width ?? 0)).toBeLessThan(plate.x);
  expect((await box(page, "Gravity in °P")).y).toBeGreaterThan(plate.y + plate.height);
});

test("a calculator keeps its inputs while the app runs", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page, "Gravity").fill("1.050");
  await page.getByRole("button", { name: "Home" }).click();
  await page.getByRole("button", { name: "Reference B" }).click();
  await expect(field(page, "Gravity")).toHaveValue("");
  await page.getByRole("button", { name: "Home" }).click();
  await page.getByRole("button", { name: "Reference A" }).click();
  await expect(field(page, "Gravity")).toHaveValue("1.050");
  await expect(result(page, "Test temperature")).toContainText("158.0 °F");
});
