import { describe, expect, it } from "vitest";
import tokensCss from "./tokens.css?raw";

type Palette = ReadonlyMap<string, string>;

/** The opaque colors (`--name: #rrggbb`) declared in one part of tokens.css. */
function colorsIn(css: string): Map<string, string> {
  return new Map([...css.matchAll(/--([\w-]+):\s*(#[0-9a-f]{6});/g)].map(([, name = "", hex = ""]) => [name, hex]));
}

const [lightCss = "", darkCss = ""] = tokensCss.split("@media (prefers-color-scheme: dark)");
const light: Palette = colorsIn(lightCss);
const darkOverrides: Palette = colorsIn(darkCss);
const dark: Palette = new Map([...light, ...darkOverrides]);

/** WCAG 2.2 relative luminance. */
function luminance(hex: string): number {
  const channel = (start: number) => {
    const value = parseInt(hex.slice(start, start + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5);
}

function contrast(palette: Palette, first: string, second: string): number {
  const [a, b] = [first, second].map((name) => {
    const hex = palette.get(name);
    if (hex === undefined) throw new Error(`tokens.css has no color --${name}`);
    return luminance(hex);
  }) as [number, number];
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

/** Every pair the design uses, from docs/design/README.md: the color, the surfaces behind it, and the ratio it needs. */
const PAIRS: { color: string; on: string[]; atLeast: number }[] = [
  // The primary result and its unit (SPEC-0002 AC-21).
  { color: "on-plate", on: ["plate"], atLeast: 7 },
  { color: "on-plate-soft", on: ["plate"], atLeast: 7 },
  // All other text.
  { color: "ink", on: ["ground", "panel", "enamel-soft", "caution-soft"], atLeast: 4.5 },
  { color: "ink-soft", on: ["ground", "panel", "enamel-soft"], atLeast: 4.5 },
  { color: "enamel", on: ["ground", "panel", "enamel-soft"], atLeast: 4.5 },
  { color: "on-enamel", on: ["enamel", "enamel-deep"], atLeast: 4.5 },
  { color: "caution", on: ["ground", "panel", "caution-soft"], atLeast: 4.5 },
  { color: "danger", on: ["ground", "panel", "danger-soft"], atLeast: 4.5 },
  // The liquid in a scale. Its lines, pattern, and marker have the colors of the plate's text.
  { color: "wort", on: ["plate"], atLeast: 3 },
  // Control borders (WCAG 2.2 SC 1.4.11).
  { color: "edge", on: ["ground", "panel"], atLeast: 3 },
];

describe.each([
  ["light", light],
  ["dark", dark],
])("the %s palette", (_, palette) => {
  it.each(PAIRS.flatMap(({ color, on, atLeast }) => on.map((surface) => ({ color, surface, atLeast }))))(
    "has --$color on --$surface at $atLeast : 1 or more",
    ({ color, surface, atLeast }) => {
      expect(contrast(palette, color, surface)).toBeGreaterThanOrEqual(atLeast);
    },
  );
});

it("computes WCAG's contrast ratios", () => {
  const known = new Map([
    ["black", "#000000"],
    ["white", "#ffffff"],
    ["gray", "#767676"],
  ]);
  expect(contrast(known, "black", "white")).toBeCloseTo(21, 5);
  expect(contrast(known, "white", "gray")).toBeCloseTo(4.54, 2);
});

it("defines every dark color in the light palette too", () => {
  expect(darkOverrides.size).toBeGreaterThan(0);
  expect([...darkOverrides.keys()].filter((name) => !light.has(name))).toEqual([]);
});
