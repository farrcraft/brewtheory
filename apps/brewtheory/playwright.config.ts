import process from "node:process";
import { defineConfig, devices } from "@playwright/test";

const port = 4173;
const baseURL = `http://localhost:${String(port)}`;

/**
 * E2E tests run against the production build in a plain browser, where the UI selects the mock command client
 * (ADR-0002, ADR-0004). Native smoke tests are separate.
 */
export default defineConfig({
  testDir: "./e2e",
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  reporter: process.env.CI ? "github" : "list",
  use: {
    baseURL,
    trace: "on-first-retry",
  },
  // WebView2 (Windows) and Android System WebView are Chromium. WebKit (macOS, iOS) is added with the mobile
  // work in PLAN-0002.
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    command: "pnpm build && pnpm preview",
    url: baseURL,
    reuseExistingServer: !process.env.CI,
    timeout: 120_000,
  },
});
