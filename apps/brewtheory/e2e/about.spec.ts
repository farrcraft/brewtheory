import { expect, test, type Page } from "@playwright/test";

const heading = (page: Page, name: string) => page.getByRole("heading", { name, exact: true, level: 1 });
const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });

test("About has the version, the privacy statement, and the licenses (SPEC-0002 AC-5)", async ({ page }) => {
  await page.goto("/");
  await button(page, "About").click();
  await expect(heading(page, "About")).toBeFocused();
  await expect(page).toHaveTitle("About · BrewTheory");
  await expect(page.getByText("Version 0.0.0-mock")).toBeVisible();
  await expect(page.getByText(/^BrewTheory works offline\..*nothing is sent anywhere\.$/)).toBeVisible();

  // One of each: a font, a crate, and an npm package. This is the real list, so their versions change.
  const software = {
    "Barlow and Barlow Condensed (fonts) 13": "SIL OPEN FONT LICENSE Version 1.1",
    "tauri \\d.*": "Permission is hereby granted",
    "react \\d.*": "Copyright (c) Meta Platforms",
  };
  for (const [name, text] of Object.entries(software)) {
    const row = page.getByRole("button", { name: new RegExp(`^${name.replace(/[()]/g, "\\$&")}$`) });
    await row.click();
    await expect(page.getByRole("dialog")).toContainText(text);
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toBeHidden();
    await expect(row).toBeFocused();
  }
  await button(page, "Back").click();
  await expect(heading(page, "BrewTheory")).toBeFocused();
});

test("back closes a license before it leaves About", async ({ page }) => {
  await page.goto("/");
  await button(page, "About").click();
  await page.getByRole("button", { name: /^serde \d/ }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.goBack();
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(heading(page, "About")).toBeVisible();
  await page.goBack();
  await expect(heading(page, "BrewTheory")).toBeVisible();
});

test("the license list isn't loaded before About is opened", async ({ page }) => {
  const scripts: Promise<string>[] = [];
  page.on("response", (response) => {
    if (new URL(response.url()).pathname.endsWith(".js")) scripts.push(response.text());
  });
  const loaded = async () => (await Promise.all(scripts)).some((script) => script.includes("SIL OPEN FONT LICENSE"));
  await page.goto("/");
  await expect(button(page, "About")).toBeVisible();
  expect(await loaded()).toBe(false);
  await button(page, "About").click();
  await expect(heading(page, "About")).toBeVisible();
  expect(await loaded()).toBe(true);
});
