import process from "node:process";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

// Set by `tauri dev` when the app runs on a device (mobile) that must reach the dev server over the network.
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig({
  plugins: [react()],

  // Tauri prints Rust errors to the same terminal; don't clear them away.
  clearScreen: false,
  server: {
    // tauri.conf.json `build.devUrl` expects this exact port.
    port: 1420,
    strictPort: true,
    host: host ?? false,
    ws: host ? { protocol: "ws", host, port: 1421 } : undefined,
    watch: {
      // The Rust side is rebuilt by `tauri dev`, not Vite.
      ignored: ["**/src-tauri/**"],
    },
  },
  build: {
    // The browser baseline (ADR-0010 Decision 4), set here so that a Vite update can't move it. The iOS deployment
    // target (tauri.conf.json, gen/apple) and the check in public/baseline.js must match.
    target: ["chrome111", "safari16.4", "ios16.4"],
  },
  preview: {
    // Playwright serves the production build here (playwright.config.ts).
    port: 4173,
    strictPort: true,
  },

  test: {
    environment: "jsdom",
    // Vitest empties CSS imports by default; tokens.test.ts reads the real palette.
    css: { include: [/styles\/tokens\.css/] },
    setupFiles: ["./src/test/setup.ts"],
    include: ["src/**/*.test.{ts,tsx}"],
    restoreMocks: true,
  },
});
