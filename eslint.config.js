// ESLint flat config (ADR-0005 Decision 5): typescript-eslint's type-checked rules everywhere, plus the React hooks
// rules for the UI, which guard against the React pitfalls named in ADR-0004.
import { statSync } from "node:fs";
import path from "node:path";
import js from "@eslint/js";
import { defineConfig, globalIgnores } from "eslint/config";
import reactHooks from "eslint-plugin-react-hooks";
import globals from "globals";
import tseslint from "typescript-eslint";
import { featureImportProblem } from "./tools/repo-tools/src/feature-imports.ts";
import { noArithmetic } from "./tools/repo-tools/src/ui-arithmetic.ts";

const UI_SRC = path.join(import.meta.dirname, "apps/brewtheory/src");

/** Test code, which ADR-0008's size and complexity limits don't cover. */
const TEST_FILES = ["**/*.test.{ts,tsx}", "apps/*/e2e/**", "apps/*/src/test/**"];

/** Browser APIs that only some modules of the UI may use (ADR-0011 Decisions 1 and 4). */
const HISTORY = {
  names: ["history", "location", "navigation"],
  message: "Use the actions in src/navigation/ (ADR-0011 Decision 1).",
};
const STORAGE = {
  names: ["localStorage", "sessionStorage", "indexedDB"],
  message: "The Rust core stores everything, through commands (ADR-0011 Decision 4).",
};

/** Rules that reject these APIs, as globals and as members of the objects that have them. */
function reject(...apis) {
  const each = (entry) => apis.flatMap(({ names, message }) => names.flatMap((name) => entry(name, message)));
  return {
    "no-restricted-globals": ["error", ...each((name, message) => ({ name, message }))],
    "no-restricted-properties": [
      "error",
      ...each((property, message) =>
        ["window", "document", "globalThis", "self"].map((object) => ({ object, property, message })),
      ),
    ],
  };
}

/** ADR-0008 Decision 4: features don't import each other. The rule itself is in feature-imports.ts, with its tests. */
const featureImports = {
  meta: { type: "problem", schema: [] },
  create(context) {
    const file = path.relative(UI_SRC, context.filename).replaceAll("\\", "/");
    const isFolder = (relative) =>
      statSync(path.join(UI_SRC, relative), { throwIfNoEntry: false })?.isDirectory() ?? false;
    const check = ({ source }) => {
      const problem = typeof source?.value === "string" ? featureImportProblem(file, source.value, isFolder) : null;
      if (problem !== null) {
        context.report({ node: source, message: `${problem} (ADR-0008)` });
      }
    };
    return {
      ImportDeclaration: check,
      ExportNamedDeclaration: check,
      ExportAllDeclaration: check,
      ImportExpression: check,
      TSImportType: check,
    };
  },
};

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

  // The UI: browser code with React hooks, organized by feature (ADR-0008).
  {
    files: ["apps/brewtheory/src/**/*.{ts,tsx}"],
    extends: [reactHooks.configs.flat["recommended-latest"]],
    languageOptions: { globals: globals.browser },
    plugins: { structure: { rules: { "feature-imports": featureImports } } },
    rules: { "structure/feature-imports": "error" },
  },
  { files: ["apps/brewtheory/src/**"], ignores: TEST_FILES, rules: reject(HISTORY, STORAGE) },
  { files: ["apps/brewtheory/src/navigation/**"], ignores: TEST_FILES, rules: reject(STORAGE) },
  { files: ["apps/brewtheory/src/commands/**/mock.ts"], rules: reject(HISTORY) },

  // All units and calculations live in Rust (SPEC-0002 AC-30).
  {
    files: ["apps/brewtheory/src/**/*.{ts,tsx}"],
    ignores: TEST_FILES,
    plugins: { boundary: { rules: { "no-arithmetic": noArithmetic } } },
    rules: { "boundary/no-arithmetic": "error" },
  },

  // Size and complexity (ADR-0008 Decision 6). A limit is a prompt to split by responsibility. For code that really has
  // one job, disable the rule in place and say why: `/* eslint-disable max-lines -- <reason> */`. ESLint reports a
  // disable comment that is no longer needed, so an exception can't go stale.
  {
    files: ["**/*.{ts,tsx}"],
    ignores: TEST_FILES,
    rules: {
      "max-lines": ["error", { max: 400 }],
      // Blank and comment lines don't count, as in clippy's `too_many_lines`.
      "max-lines-per-function": ["error", { max: 100, skipBlankLines: true, skipComments: true }],
      complexity: ["error", { max: 15 }],
    },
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

  // The baseline check runs in webviews that are too old for the app, so it must stay an ES5 classic script.
  {
    files: ["apps/brewtheory/public/baseline.js"],
    languageOptions: { ecmaVersion: 5, sourceType: "script", globals: globals.browser },
  },
);
