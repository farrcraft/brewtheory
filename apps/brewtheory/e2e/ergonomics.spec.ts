import { expect, test, type Page } from "@playwright/test";
import { ergonomicsProblems } from "./ergonomics";

// The ergonomics checks themselves, on pages that break one rule each.

// Each page is checked in every size and appearance, as in screens.spec.ts.
test.describe.configure({ timeout: 90_000 });

async function problemsOf(page: Page, body: string, css = ""): Promise<string[]> {
  await page.setContent(`<!doctype html>
    <html lang="en">
      <head>
        <title>Test page</title>
        <style>
          body { margin: 16px; font: 17px/1.4 sans-serif; color: #000; background: #fff; }
          button, input { box-sizing: border-box; min-width: 48px; min-height: 48px; font: inherit; color: #000; background: #fff; }
          .row { display: flex; flex-wrap: wrap; gap: 8px; }
          .small { font-size: 15px; }
          ${css}
        </style>
      </head>
      <body>${body}</body>
    </html>`);
  return ergonomicsProblems(page);
}

test("a page that keeps every rule has no problems", async ({ page }) => {
  const body = `
    <h1>Gravity</h1>
    <div class="row"><button>Clear</button><button>Undo</button></div>
    <p><label for="og">Original gravity</label></p>
    <input id="og" value="1.050" style="width: 100%">
    <p class="small">Read it at 20 °C.</p>
    <label class="row" style="min-height: 48px"><input type="radio" style="min-width: 0; min-height: 0"> SG</label>
    <div style="height: 60px; margin-top: 8px; overflow-y: auto" tabindex="0"><p>One</p><p>Two</p><p>Three</p></div>`;
  expect(await problemsOf(page, body)).toEqual([]);
});

const BROKEN: Record<string, { body: string; css?: string; problem: RegExp }> = {
  "a small target": {
    body: "<button style='height: 40px; min-height: 0'>Clear</button>",
    problem: /^phone: target too small: button "Clear" is .* × 40 px$/,
  },
  "targets side by side": {
    body: "<div class='row' style='gap: 4px'><button>Clear</button><button>Undo</button></div>",
    problem: /^desktop: targets too close: button "Clear" and button "Undo" are 4 px apart$/,
  },
  "targets one above the other": {
    body: "<button style='display: block'>Clear</button><button style='display: block'>Undo</button>",
    problem: /^phone: targets too close: .* are 0 px apart$/,
  },
  "tiny text": {
    body: "<p style='font-size: 13px'>Version 1</p>",
    problem: /^phone: text too small: "Version 1" has 13 px$/,
  },
  "small text in a field": {
    body: "<input aria-label='Gravity' style='font-size: 15px'>",
    problem: /^phone: text too small: input "Gravity" has 15 px$/,
  },
  "small text on a button": {
    body: "<button style='font-size: 15px'>Clear</button>",
    problem: /^phone: text too small: "Clear" has 15 px$/,
  },
  "small body text": {
    body: "<p>Text</p>",
    css: "body { font-size: 15px; }",
    problem: /^phone: text too small: the page/,
  },
  "faint text": {
    body: "<p style='color: #888'>Text</p>",
    problem: /^phone, light: accessibility \(color-contrast\)/,
  },
  "faint large text": {
    // 3.5 : 1, which WCAG AA allows at this size.
    body: "<p style='font-size: 40px; color: #888'>18.4</p>",
    problem: /^desktop, light: contrast too low: p has 3\.5\d* : 1$/,
  },
  "text that is faint only in the dark": {
    body: "<p>Text</p>",
    css: "@media (prefers-color-scheme: dark) { body { background: #000; color: #444; } }",
    problem: /^phone, dark: accessibility \(color-contrast\)/,
  },
  "a primary result that is too small": {
    body: "<p data-primary-result='value'><span style='font-size: 33px'>18.4</span></p>",
    problem: /^phone, light: primary result too small: 33 px, not 34 px$/,
  },
  "a primary result that is too faint": {
    // 4.5 : 1, which is enough for any other text.
    body: "<p data-primary-result='value' style='color: #767676'><span style='font-size: 40px'>18.4</span></p>",
    problem: /^desktop, light: primary result too faint: 4\.5\d* : 1$/,
  },
  "a button without a name": { body: "<button></button>", problem: /accessibility \(button-name\)/ },
  "content wider than a small phone": {
    body: "<div style='width: 340px'>Wide</div>",
    problem: /^320 px wide: scrolls sideways: /,
  },
  "a part that scrolls sideways": {
    body: "<div style='overflow-x: auto' tabindex='0'><div style='width: 2000px'>Wide</div></div>",
    problem: /^desktop: scrolls sideways: div by /,
  },
  "a line that is cut off": {
    body: "<p style='width: 60px; overflow: hidden; white-space: nowrap'>Original gravity</p>",
    problem: /^phone: text cut off: "Original gravity" by p/,
  },
  "a fixed height that cuts off large text": {
    body: "<div style='height: 1.6rem; overflow: hidden'>Gravity</div>",
    problem: /^phone with Android text at 200 %: text cut off: "Gravity" by div/,
  },
  "large text that sticks out of its button": {
    body: "<button style='width: 4rem'>Clear</button>",
    problem: /^desktop with Android text at 200 %: text cut off: "Clear" by button/,
  },
  "a field that is too low for large text": {
    body: "<input aria-label='Gravity' value='1.050' style='height: 48px; padding: 8px'>",
    problem: /^phone with Android text at 200 %: text cut off: in input "Gravity"/,
  },
  "a control under something else": {
    body: "<button>Clear</button><div style='position: fixed; inset: 0; background: #fff'></div>",
    problem: /^phone, landscape: can't be reached: button "Clear"$/,
  },
  "a control below a page that doesn't scroll": {
    body: "<div style='height: 300px; overflow: hidden'><div style='height: 400px'></div><button>Clear</button></div>",
    problem: /^phone, landscape: can't be reached: button "Clear"$/,
  },
  "large text on top of other text": {
    body: "<div style='height: 20px'>One</div><div>Two</div>",
    problem: /^phone with Android text at 200 %: text overlaps: "One" and "Two"$/,
  },
};

for (const [name, { body, css, problem }] of Object.entries(BROKEN)) {
  test(`finds ${name}`, async ({ page }) => {
    expect(await problemsOf(page, body, css)).toContainEqual(expect.stringMatching(problem));
  });
}

test("checks only the sheet while one is open, and puts the text back", async ({ page }) => {
  const body = `
    <button style="height: 20px; font-size: 18px">Behind</button>
    <dialog aria-label="Units"><button style="height: 30px; min-height: 0">Close</button></dialog>`;
  await page.setContent(body);
  const fontSize = () => page.evaluate(() => document.querySelector("button")?.style.fontSize);
  await page.evaluate(() => {
    document.querySelector("dialog")?.showModal();
  });
  const problems = (await ergonomicsProblems(page)).filter((problem) => problem.includes("target too small"));
  expect(problems.length).toBeGreaterThan(0);
  expect(problems.filter((problem) => !problem.includes("Close"))).toEqual([]);
  expect(await fontSize()).toBe("18px");
});
