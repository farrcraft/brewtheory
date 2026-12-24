import { expect, test } from "@playwright/test";

test("shows app info from mock commands, and keeps working offline after the first load", async ({
  page,
  context,
  baseURL,
}) => {
  // ADR-0002 D1: the app must never depend on the network. Any request to another origin (a CDN, web font,
  // analytics) fails the test.
  const appOrigin = new URL(baseURL ?? "").origin;
  const foreignRequests: string[] = [];
  page.on("request", (request) => {
    if (new URL(request.url()).origin !== appOrigin) foreignRequests.push(request.url());
  });

  await page.goto("/");
  await expect(page.getByRole("heading", { name: "BrewTheory" })).toBeVisible();
  await expect(page.getByText("Version 0.0.0-mock")).toBeVisible();
  await expect(page.getByRole("status")).toHaveText(/Mock commands/);
  // The first load includes the fonts, which the browser fetches once the text that uses them is on the page.
  await page.evaluate(async () => {
    await document.fonts.ready;
  });

  // With the network gone the loaded app keeps working: nothing it already did needs a retry or a fetch.
  // (A cold start offline is covered by the native app, whose assets are local; see ADR-0002.)
  const failedRequests: string[] = [];
  page.on("requestfailed", (request) => failedRequests.push(request.url()));
  await context.setOffline(true);
  await expect(page.getByRole("heading", { name: "BrewTheory" })).toBeVisible();
  await expect(page.getByRole("alert")).toHaveCount(0);

  expect(foreignRequests).toEqual([]);
  expect(failedRequests).toEqual([]);
});
