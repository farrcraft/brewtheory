import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { useGentleModel } from "./models";

const field = (page: Page) => page.getByRole("textbox", { name: "Gravity", exact: true });
const plate = (page: Page) => page.getByRole("group", { name: "Test temperature", exact: true });
const marker = (page: Page) => page.locator("[data-marker]");

/** Where things are on the scale, in percent of its track. The numbers are only those that show. */
const drawn = (page: Page) =>
  page.locator("[data-scale]").evaluate((scale) => {
    const [track, row] = [...scale.children].map((part) => part.getBoundingClientRect());
    if (track === undefined || row === undefined) throw new Error("the scale has no track or no numbers");
    const percent = (x: number) => (100 * (x - track.left)) / track.width;
    const center = ({ left, right }: DOMRect) => percent((left + right) / 2);
    const box = scale.closest("[role=group]")?.getBoundingClientRect() ?? new DOMRect();
    const numbers = [...(scale.children[1]?.children ?? [])]
      .filter((number) => number.checkVisibility({ visibilityProperty: true }))
      .map((number) => ({ text: number.textContent, box: number.getBoundingClientRect() }));
    const mark = scale.querySelector("[data-marker]");
    const shape = mark?.firstElementChild?.getBoundingClientRect();
    return {
      numbers: numbers.map(({ text, box: at }) => ({ text, at: center(at) })),
      numbersFit: numbers.every(
        ({ box: at }, index) =>
          at.left >= box.left && at.right <= box.right && at.left > (numbers[index - 1]?.box.right ?? -Infinity),
      ),
      marker: mark === null ? null : percent(mark.getBoundingClientRect().left),
      shape: shape === undefined ? null : [percent(shape.left), percent(shape.right)],
      untested: [...scale.querySelectorAll("[data-untested]")].map((region) => {
        const { left, right } = region.getBoundingClientRect();
        return [percent(left), percent(right)];
      }),
    };
  });

test.beforeEach(async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
});

test("the marker is where the core puts it, and only the primary result has a scale (SPEC-0002 AC-35, AC-36)", async ({
  page,
}) => {
  await page.goto("/calculators/reference_a");
  await field(page).fill("1");
  await expect(plate(page)).toContainText("68.0 °F");
  const first = await drawn(page);
  expect(first.marker).toBeCloseTo(21.1, 0);
  expect(first.numbers.map(({ text }) => text)).toEqual(["30", "60", "90", "120", "150", "180", "210"]);
  first.numbers.forEach(({ at }, index) => {
    expect(at).toBeCloseTo((100 * index) / 6, 0);
  });

  await field(page).fill("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  const second = await drawn(page);
  expect(second.marker).toBeCloseTo(71.1, 0);
  expect(second.numbers).toEqual(first.numbers);
  await expect(page.locator("[data-scale]")).toHaveCount(1);

  await page.goto("/calculators/reference_b");
  await field(page).fill("1.050");
  await expect(page.getByText("12.4")).toBeVisible();
  await expect(page.locator("[data-scale]")).toHaveCount(0);
});

test("another model moves the marker, and leaves the scale's numbers (SPEC-0002 AC-36)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page).fill("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  const steep = await drawn(page);
  await page.getByRole("button", { name: "How is this calculated? Test temperature" }).click();
  await page.getByRole("radio", { name: "Gentle test model" }).check();
  await expect(plate(page)).toContainText("113.0 °F");
  const gentle = await drawn(page);
  expect(gentle.numbers).toEqual(steep.numbers);
  expect(gentle.marker).toBeCloseTo(46.1, 0);
  expect(gentle.untested).toHaveLength(2);
});

test("an arrowhead at the end shows that the value is off the scale (SPEC-0002 AC-38)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page).fill("1.1");
  await expect(plate(page)).toContainText("248.0 °F");
  await expect(marker(page)).toHaveAttribute("data-marker", "above");
  const above = await drawn(page);
  expect(above.marker).toBeCloseTo(100, 0);
  expect(above.shape?.[1]).toBeGreaterThan(101);
  await expect(page.getByRole("img", { name: "Warning" })).toHaveCount(0);

  await field(page).fill("0.970");
  await expect(plate(page)).toContainText("14.0 °F");
  await expect(marker(page)).toHaveAttribute("data-marker", "below");
  const below = await drawn(page);
  expect(below.marker).toBeCloseTo(0, 0);
  expect(below.shape?.[0]).toBeLessThan(-1);
});

test("the scale marks what the model wasn't tested on, and a warning says it (SPEC-0002 AC-39)", async ({ page }) => {
  await useGentleModel(page);
  await page.goto("/calculators/reference_a");
  await field(page).fill("1.140");
  await expect(plate(page)).toContainText("194.0 °F");
  const [below, above] = (await drawn(page)).untested;
  expect(below?.[0]).toBeCloseTo(0, 0);
  expect(below?.[1]).toBeCloseTo(21.1, 0);
  expect(above?.[0]).toBeCloseTo(61.1, 0);
  expect(above?.[1]).toBeCloseTo(100, 0);
  await expect(page.getByText(/^Test temperature is outside 68\.0 °F to 140\.0 °F/)).toBeVisible();
});

test("without a value the scale stays, with no marker (SPEC-0002 AC-40)", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await page.goto("/calculators/reference_a");
  await field(page).fill("1.050");
  await expect(marker(page)).toHaveCount(1);
  const withValue = { ...(await drawn(page)), height: (await plate(page).boundingBox())?.height };
  for (const text of ["", "1.350"]) {
    await field(page).fill(text);
    await expect(marker(page)).toHaveCount(0);
    const without = { ...(await drawn(page)), height: (await plate(page).boundingBox())?.height };
    expect(without).toEqual({ ...withValue, marker: null, shape: null });
  }
});

test("screen readers and the keyboard skip the scale (SPEC-0002 AC-41)", async ({ page }) => {
  await page.goto("/calculators/reference_a");
  await field(page).fill("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  const tree = await plate(page).ariaSnapshot();
  expect(tree).toContain("158.0");
  expect(tree).not.toContain("210");
  expect(
    await page
      .locator("[data-scale] *")
      .evaluateAll((all) => all.filter((each) => "tabIndex" in each && each.tabIndex >= 0).length),
  ).toBe(0);
});

test("the numbers fit, and both ends show (SPEC-0002 AC-42)", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await page.goto("/calculators/reference_a");
  await expect(page.locator("[data-scale]")).toBeInViewport({ ratio: 1 });
  const shown: number[] = [];
  for (const [width, textSize] of [
    [1280, "100%"],
    [360, "100%"],
    [320, "100%"],
    [1280, "200%"],
    [360, "200%"],
    [320, "200%"],
    [320, "100%"],
  ] as const) {
    await page.setViewportSize({ width, height: 640 });
    // As on iOS. The ergonomics checks enlarge the text as Android does, too.
    await page.evaluate((size) => {
      document.documentElement.style.fontSize = size;
    }, textSize);
    await expect.poll(async () => (await drawn(page)).numbersFit, `${String(width)} px, ${textSize}`).toBe(true);
    const texts = (await drawn(page)).numbers.map(({ text }) => text);
    expect([texts[0], texts.at(-1)]).toEqual(["30", "210"]);
    shown.push(texts.length);
  }
  // Fewer when space is short, and all of them again afterwards.
  expect(shown[0]).toBe(7);
  expect(shown[5]).toBeLessThan(7);
  // The few numbers of the last step fit here too, so wait until the scale has measured itself again.
  await expect.poll(async () => (await drawn(page)).numbers.length).toBe(shown[2]);
});

test("the app's security policy allows the scale", async ({ page }) => {
  const config = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8")) as {
    app: { security: { csp: string } };
  };
  await page.route("**/calculators/reference_a", async (route) => {
    const response = await route.fetch();
    await route.fulfill({
      response,
      headers: { ...response.headers(), "content-security-policy": config.app.security.csp },
    });
  });
  await page.addInitScript(() => {
    document.addEventListener("securitypolicyviolation", ({ violatedDirective, blockedURI }) => {
      document.documentElement.dataset.violation = `${violatedDirective} ${blockedURI}`;
    });
  });
  await page.goto("/calculators/reference_a");
  await field(page).fill("1.050");
  await expect(plate(page)).toContainText("158.0 °F");
  expect((await drawn(page)).marker).toBeCloseTo(71.1, 0);
  await expect(page.locator("html")).not.toHaveAttribute("data-violation");
  // The policy is in force: it blocks a style attribute in markup.
  await page.evaluate(() => {
    document.body.insertAdjacentHTML("beforeend", "<p style='color: red'></p>");
  });
  await expect(page.locator("html")).toHaveAttribute("data-violation", /^style-src/);
});
