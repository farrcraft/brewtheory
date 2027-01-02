import { expect, test, type Page } from "@playwright/test";

const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const heading = (page: Page, name: string) => page.getByRole("heading", { name, exact: true, level: 1 });
const radio = (page: Page, name: string) => page.getByRole("radio", { name, exact: true });

/** Opens a sheet, and closes it again. */
async function lookInto(page: Page, opener: string | RegExp, text: string) {
  await page.getByRole("button", { name: opener }).click();
  await expect(page.getByRole("dialog")).toContainText(text);
  await button(page, "Close").click();
  await expect(page.getByRole("dialog")).toBeHidden();
}

/** Every screen and kind of sheet, from home and back, with a calculation on the way. A new screen belongs here. */
async function visitEverything(page: Page) {
  await expect(heading(page, "BrewTheory")).toBeVisible();
  await button(page, "Reference A").click();
  await page.getByRole("textbox", { name: "Gravity" }).fill("1.050");
  await expect(page.getByRole("group", { name: "Test temperature" })).toContainText("158.0 °F");
  await lookInto(page, "How is this calculated? Test temperature", "T = V + 1000 × (SG − 1)");
  await lookInto(page, "SG, unit of Gravity", "Choose a unit");
  await button(page, "Home").click();

  await button(page, "Reference B").click();
  await expect(heading(page, "Reference B")).toBeVisible();
  await button(page, "Home").click();

  await button(page, "Units").click();
  await expect(heading(page, "Units")).toBeVisible();
  for (const system of ["Metric", "US"]) {
    await radio(page, system).click();
    await expect(radio(page, system)).toBeChecked();
  }
  await lookInto(page, "SG, unit of Gravity", "SG");
  await button(page, "Back").click();

  await button(page, "About").click();
  await expect(heading(page, "About")).toBeVisible();
  await lookInto(page, /^Barlow/, "SIL OPEN FONT LICENSE");
  await button(page, "Back").click();
  await expect(heading(page, "BrewTheory")).toBeVisible();
}

test("every screen works with the network blocked (SPEC-0002 AC-29)", async ({ page, context, baseURL }) => {
  const appOrigin = new URL(baseURL ?? "").origin;
  const requests: { url: string; type: string }[] = [];
  page.on("request", (request) => requests.push({ url: request.url(), type: request.resourceType() }));
  page.on("websocket", (socket) => requests.push({ url: socket.url(), type: "websocket" }));
  await page.route(
    (url) => url.origin !== appOrigin,
    (route) => route.abort(),
  );

  // The browser build gets the app's own files from the test server, each screen's when it is first opened. In the native
  // app they are local. Nothing else may be asked for.
  await page.goto("/");
  await visitEverything(page);
  await page.evaluate(() => document.fonts.ready.then(() => undefined));
  const files = ["document", "script", "stylesheet", "font", "image", "other"];
  expect(requests.filter(({ url, type }) => new URL(url).origin !== appOrigin || !files.includes(type))).toEqual([]);

  // With those loaded, nothing is asked for at all.
  requests.length = 0;
  await context.setOffline(true);
  await visitEverything(page);
  expect(requests).toEqual([]);
});
