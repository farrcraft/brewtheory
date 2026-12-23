import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { featureImportProblem } from "./feature-imports.ts";

const FOLDERS = ["commands/units", "commands/preferences"];

function problem(file: string, source: string): string | null {
  return featureImportProblem(file, source, (relative) => FOLDERS.includes(relative));
}

describe("featureImportProblem", () => {
  test("allows a feature its own files, the shared code, and packages", () => {
    assert.equal(problem("features/units/Screen.tsx", "./Row"), null);
    assert.equal(problem("features/units/parts/Row.tsx", "../Screen"), null);
    assert.equal(problem("features/units/Screen.tsx", "../../commands"), null);
    assert.equal(problem("features/units/Screen.tsx", "../../commands/units/client"), null);
    assert.equal(problem("features/units/Screen.tsx", "../../components/Field"), null);
    assert.equal(problem("features/units/Screen.tsx", "react"), null);
  });

  test("rejects a feature importing another feature", () => {
    assert.match(
      problem("features/units/Screen.tsx", "../batches") ?? "",
      /`units` can't import the feature `batches`/,
    );
    assert.match(problem("features/units/parts/Row.tsx", "../../batches/List") ?? "", /`batches`/);
    assert.match(problem("features/units/Screen.tsx", "../../features/batches") ?? "", /`batches`/);
  });

  test("treats a one-file feature as a feature", () => {
    assert.match(problem("features/about.tsx", "./units") ?? "", /`about` can't import the feature `units`/);
    assert.match(problem("features/units/Screen.tsx", "../about.tsx") ?? "", /`about`/);
    assert.equal(problem("features/about.test.tsx", "./about"), null);
  });

  test("rejects shared code importing a feature", () => {
    assert.match(problem("components/Field.tsx", "../features/units") ?? "", /shared code/);
    assert.match(problem("commands/units/mock.ts", "../../features/units") ?? "", /shared code/);
  });

  test("lets the files directly in src/ compose features", () => {
    assert.equal(problem("App.tsx", "./features/units"), null);
  });

  test("keeps the command clients of two features apart", () => {
    assert.match(problem("commands/units/mock.ts", "../preferences/mock") ?? "", /`preferences`/);
    assert.match(problem("commands/units/mock.ts", "../preferences") ?? "", /`preferences`/);
    assert.equal(problem("commands/units/mock.ts", "../fixture"), null);
    assert.equal(problem("commands/units/mock.ts", "./client"), null);
    assert.equal(problem("commands/mock.ts", "./units/mock"), null);
  });
});
