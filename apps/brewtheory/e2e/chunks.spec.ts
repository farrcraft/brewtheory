import { expect, test } from "@playwright/test";

/** Text that only the mock client and its fixtures contain. */
const MOCK_ONLY = ["0.0.0-mock", "brewtheory.mock.preferences", "first launch in the US", "Steep test model"];

test("loads the mock and its fixtures as a separate chunk, not at startup", async ({ page, request, baseURL }) => {
  // The native app loads only what index.html names (PLAN-0004/T6).
  const html = await (await request.get("/")).text();
  const atStartup = [...html.matchAll(/(?:src|href)="([^"]+\.js)"/g)].map(
    ([, path]) => new URL(path ?? "", baseURL).href,
  );
  const later: string[] = [];
  page.on("response", (response) => {
    const url = response.url();
    if (new URL(url).pathname.endsWith(".js") && !atStartup.includes(url)) later.push(url);
  });
  await page.goto("/");
  await expect(page.getByRole("status")).toHaveText(/Mock commands/);

  const load = async (urls: string[]) =>
    (await Promise.all(urls.map(async (url) => (await request.get(url)).text()))).join("\n");
  const [startup, mock] = [await load(atStartup), await load(later)];
  // React is in the first chunk, so this isn't an empty file passing by accident.
  expect(startup.length).toBeGreaterThan(50_000);
  for (const text of MOCK_ONLY) {
    expect(startup).not.toContain(text);
    expect(mock).toContain(text);
  }
});
