import process from "node:process";
import { defineConfig, devices } from "@playwright/test";

const port = 4173;
const baseURL = `http://localhost:${String(port)}`;

/** The shared components on a page of their own, built apart from the app (`pnpm gallery`). */
export const GALLERY_URL = "http://localhost:4174";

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
  // WebView2 (Windows) and Android System WebView are Chromium. Playwright's WebKit stands in for WKWebView on
  // macOS and iOS (PLAN-0002 PC-6); it is close, not identical, so the native smoke tests still run on devices.
  projects: [
    { name: "chromium", use: { ...devices["Desktop Chrome"] } },
    { name: "webkit", use: { ...devices["Desktop Safari"] } },
  ],
  webServer: [
    { command: "pnpm build && pnpm preview", url: baseURL },
    { command: "pnpm gallery", url: GALLERY_URL },
  ].map((server) => ({ ...server, reuseExistingServer: !process.env.CI, timeout: 120_000 })),
});
