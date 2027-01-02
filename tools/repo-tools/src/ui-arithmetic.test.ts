import assert from "node:assert/strict";
import path from "node:path";
import { describe, test } from "node:test";
import { ESLint } from "eslint";

// The rule as the repository's own config applies it, because it needs types, and because its scope matters as much.
const ROOT = path.join(import.meta.dirname, "../../..");
const eslint = new ESLint({ cwd: ROOT });

/** What the rule says about `code` in a file of the UI. The file has to exist, but its text isn't read. */
async function problems(code: string, file = "features/calculator/shown.ts"): Promise<string[]> {
  const [result] = await eslint.lintText(code, { filePath: path.join(ROOT, "apps/brewtheory/src", file) });
  assert.ok(result !== undefined);
  assert.equal(result.fatalErrorCount, 0);
  return result.messages
    .filter(({ ruleId }) => ruleId === "boundary/no-arithmetic")
    .map(({ message }) => /^`(.+?)`/.exec(message)?.[1] ?? message);
}

const BAD: [code: string, found: string][] = [
  ["export const f = (sg: number) => (sg - 1) * 1000;", "-"],
  ["export const f = (sg: number) => sg * 1000;", "*"],
  ["export const f = (f: number) => f / 1.8;", "/"],
  ["export const f = (a: number) => a % 2;", "%"],
  ["export const f = (a: number) => a ** 2;", "**"],
  ["export const f = (a: number, b: number) => a + b;", "+"],
  ["export const f = (a: 1 | 2, b: number) => a + b;", "+"],
  ["export let n = 0; export const f = (a: number) => { n += a; };", "+="],
  ["export let n = 1; export const f = (a: number) => { n *= a; };", "*="],
  ["export let n = 0; export const f = () => { n++; };", "++"],
  ["export const f = (a: number) => -a;", "-"],
  ["export const f = (text: string) => +text;", "+"],
  ["export const f = (a: number) => Math.round(a);", "Math"],
  ["export const f = (a: number) => a.toFixed(1);", "toFixed"],
  ["export const f = (a: number) => a.toPrecision(3);", "toPrecision"],
  ["export const f = (a: number) => a.toLocaleString();", "toLocaleString"],
  ["export const f = () => new Intl.NumberFormat();", "NumberFormat"],
  ["export const f = (text: string) => parseFloat(text);", "parseFloat"],
  ["export const f = (text: string) => window.parseFloat(text);", "parseFloat"],
  ["export const f = (text: string) => Number(text);", "Number"],
  ["export const f = (texts: string[]) => texts.map(Number);", "Number"],
  ["export const f = (input: HTMLInputElement) => input.valueAsNumber;", "valueAsNumber"],
  ['export const f = (a: number) => a["toFixed"](1);', "toFixed"],
];

const GOOD = [
  'export const f = (number: string, unit: string) => number + " " + unit;',
  "export const f = (number: string, unit: string) => `${number} ${unit}`;",
  'export const f = (text: string, count: number) => text + String(count) + "%";',
  "export const f = (a: number, b: number) => a > b;",
  "export const index = -1;",
  'export const f = (items: string[]) => new Intl.ListFormat("en").format(items);',
  "export interface Reading { Number: number; toFixed: string }",
];

describe("boundary/no-arithmetic", () => {
  for (const [code, found] of BAD) {
    test(`rejects ${code}`, async () => {
      assert.ok((await problems(code)).includes(found));
    });
  }

  for (const code of GOOD) {
    test(`allows ${code}`, async () => {
      assert.deepEqual(await problems(code), []);
    });
  }

  test("covers all of the UI, except its tests", async () => {
    const code = "export const f = (a: number) => a * 2;";
    for (const file of [
      "features/units/UnitsScreen.tsx",
      "components/NumberField.tsx",
      "session/units.ts",
      "App.tsx",
    ]) {
      assert.deepEqual(await problems(code, file), ["*"], file);
    }
    assert.deepEqual(await problems(code, "session/units.test.ts"), []);
  });
});
