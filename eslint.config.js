// ESLint flat config (ADR-0005 Decision 5): typescript-eslint's type-checked rules everywhere, plus the React hooks
// rules for the UI, which guard against the React pitfalls named in ADR-0004.
import js from "@eslint/js";
import { defineConfig, globalIgnores } from "eslint/config";
import reactHooks from "eslint-plugin-react-hooks";
import globals from "globals";
import tseslint from "typescript-eslint";

export default defineConfig(
  globalIgnores([
    "**/node_modules/",
    "**/dist/",
    "**/target/",
    "**/coverage/",
    "**/playwright-report/",
    "**/test-results/",
    // Generated from Rust (tauri-specta); fixed by regenerating, never by hand.
    "apps/*/src/bindings/",
    "apps/*/src-tauri/",
    "reference/",
    "docs/",
  ]),

  js.configs.recommended,
  tseslint.configs.strictTypeChecked,
  tseslint.configs.stylisticTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
  },

  // The UI: browser code with React hooks.
  {
    files: ["apps/brewtheory/src/**/*.{ts,tsx}"],
    extends: [reactHooks.configs.flat["recommended-latest"]],
    languageOptions: { globals: globals.browser },
  },

  // Node-side code: build config, E2E tests, repository tools.
  {
    files: ["apps/*/*.ts", "apps/*/e2e/**/*.ts", "tools/**/*.ts"],
    languageOptions: { globals: globals.node },
  },
  {
    files: ["tools/**/*.test.ts"],
    rules: {
      // node:test's `describe` and `test` return promises that the runner tracks itself.
      "@typescript-eslint/no-floating-promises": [
        "error",
        { allowForKnownSafeCalls: [{ from: "package", package: "node:test", name: ["describe", "test"] }] },
      ],
    },
  },

  // Plain JS config files are not part of any TS project.
  {
    files: ["**/*.js"],
    extends: [tseslint.configs.disableTypeChecked],
    languageOptions: { globals: globals.node },
  },
);
