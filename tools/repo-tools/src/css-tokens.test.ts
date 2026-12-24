import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { cssTokenProblems } from "./css-tokens.ts";

function messages(css: string): string[] {
  return cssTokenProblems(css).map((problem) => problem.message);
}

function rejects(css: string, expected: RegExp): void {
  const found = messages(css);
  assert.equal(found.length, 1, `${css} gave ${JSON.stringify(found)}`);
  assert.match(found[0] ?? "", expected);
}

describe("cssTokenProblems", () => {
  test("allows tokens, relative sizes, and lengths that aren't type", () => {
    const good = `
      .field:hover, .field:focus-visible {
        color: var(--ink);
        background: color-mix(in srgb, var(--on-plate) 22%, transparent);
        border: 1.5px solid currentColor;
        font-size: var(--size-body);
        outline-color: CanvasText;
      }
      .sub { font: var(--weight-strong) 0.68em/1 var(--font-reading) }
    `;
    assert.deepEqual(messages(good), []);
  });

  test("rejects raw colors in every notation", () => {
    rejects(".a { color: #fff; }", /raw color `#fff` in `color`/);
    rejects(".a { background: #1D3F8A80 }", /#1D3F8A80/);
    rejects(".a { box-shadow: 0 1px 2px rgba(0, 0, 0, 0.5); }", /rgba\(/);
    rejects(".a { border-color: oklch(60% 0.2 20); }", /oklch\(/);
    rejects(".a { fill: Red; }", /`Red`/);
    rejects(".a { background: linear-gradient(white, var(--panel)); }", /`white`/);
    rejects(".a { background: color-mix(in srgb, black 20%, var(--panel)); }", /`black`/);
    rejects(".a { --local: #123456; }", /`--local`/);
  });

  test("rejects font sizes in absolute units", () => {
    rejects(".a { font-size: 13px; }", /absolute font size `13px` in `font-size`/);
    rejects(".a { font-size: clamp(1rem, 4vw, 20px); }", /20px/);
    rejects(".a { font: 600 .5px/1 var(--font-text); }", /`\.5px`/);
    rejects(".a { font-size: 12pt; }", /12pt/);
    rejects(".a { --size-local: 13px; }", /--size-local/);
  });

  test("ignores names that only look like colors", () => {
    const good = `
      /* color: #fff; font-size: 13px; */
      #fade:hover { color: var(--red); }
      .tan { animation-name: tan; grid-area: red; }
      .icon { background: url(./a.svg#fff); }
      .quote::before { content: "; color: #fff;"; }
    `;
    assert.deepEqual(messages(good), []);
  });

  test("checks nested rules and media queries, and reports the line", () => {
    const css = [
      ".a {",
      "  &:hover {",
      "    color: red;",
      "  }",
      "}",
      "@media (width > 40rem) {",
      "  .a { color: #000 }",
      "}",
    ];
    assert.deepEqual(
      cssTokenProblems(css.join("\n")).map((problem) => problem.line),
      [3, 7],
    );
  });
});
