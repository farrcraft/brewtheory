/**
 * The design token check (ADR-0010 Decision 3): the app's CSS takes its colors and type sizes from `tokens.css`, so raw
 * colors and font sizes in absolute units are rejected everywhere else.
 *
 * Usage: `node tools/repo-tools/src/css-tokens.ts` (run by `just lint`).
 */
import { globSync, readFileSync } from "node:fs";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

const UI_SRC = "apps/brewtheory/src";
const TOKENS = `${UI_SRC}/styles/tokens.css`;

export interface CssProblem {
  line: number;
  message: string;
}

// `transparent`, `currentcolor`, and the system colors that forced-colors mode needs aren't in the list: they are allowed.
const NAMED_COLORS = new Set(
  `
  aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet brown burlywood
  cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod
  darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon
  darkseagreen darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray
  dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green
  greenyellow grey honeydew hotpink indianred indigo ivory khaki lavender lavenderblush lawngreen lemonchiffon
  lightblue lightcoral lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon
  lightseagreen lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen magenta
  maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue mediumspringgreen
  mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite navy oldlace olive
  olivedrab orange orangered orchid palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru
  pink plum powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown seagreen
  seashell sienna silver skyblue slateblue slategray slategrey snow springgreen steelblue tan teal thistle tomato
  turquoise violet wheat white whitesmoke yellow yellowgreen
  `
    .trim()
    .split(/\s+/),
);

/** Properties whose value can hold a color. Elsewhere, a word like `tan` or `red` is a name (an animation, a grid area). */
const COLOR_PROPERTY = /^--|color|background|border|outline|shadow|fill|stroke|column-rule|text-decoration|mask|filter/;
const RAW_COLOR = /#[0-9a-f]{3,8}\b|\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(/i;
const FONT_SIZE_PROPERTY = /^(?:font|font-size|--.*(?:font|size).*)$/;
const ABSOLUTE_LENGTH = /(?<![\w.-])[\d.]+(?:px|pt|pc|cm|mm|in|q)\b/i;

/** Replaces the parts that aren't code with spaces, so positions stay the same. */
function blank(css: string, pattern: RegExp): string {
  return css.replace(pattern, (match) => match.replace(/[^\n]/g, " "));
}

/** The raw colors and absolute font sizes in one stylesheet. */
export function cssTokenProblems(css: string): CssProblem[] {
  const code = blank(css, /\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|\burl\([^)"']*\)/g);
  const problems: CssProblem[] = [];
  // A declaration is `property: value` up to `;` or `}`. A selector such as `a:hover {` ends in `{`, so it never matches.
  for (const match of code.matchAll(/(?<=^|[{};])\s*([\w-]+)\s*:([^{};]*)(?=[;}]|$)/g)) {
    const [whole, name = "", value = ""] = match;
    const property = name.toLowerCase();
    const line = code.slice(0, match.index + whole.indexOf(name)).split("\n").length;

    const color = RAW_COLOR.exec(value)?.[0] ?? (COLOR_PROPERTY.test(property) ? namedColor(value) : undefined);
    if (color !== undefined) {
      problems.push({ line, message: `raw color \`${color}\` in \`${name}\`; use a color token from tokens.css` });
    }
    const size = FONT_SIZE_PROPERTY.test(property) ? ABSOLUTE_LENGTH.exec(value)?.[0] : undefined;
    if (size !== undefined) {
      problems.push({
        line,
        message: `absolute font size \`${size}\` in \`${name}\`; use a \`--size-*\` token, which follows the text-size setting`,
      });
    }
  }
  return problems;
}

function namedColor(value: string): string | undefined {
  // `--red` and `red-ish` are names, not colors.
  return value.match(/(?<![\w-])[a-z]+(?![\w-])/gi)?.find((word) => NAMED_COLORS.has(word.toLowerCase()));
}

function main(): void {
  const root = path.resolve(import.meta.dirname, "../../..");
  const files = globSync(`${UI_SRC}/**/*.css`, { cwd: root }).map((file) => file.replaceAll("\\", "/"));
  if (!files.includes(TOKENS)) {
    console.error(`css-tokens: ${TOKENS} is missing`);
    process.exit(1);
  }
  const checked = files.filter((file) => file !== TOKENS).sort();
  const problems = checked.flatMap((file) =>
    cssTokenProblems(readFileSync(path.join(root, file), "utf8")).map((problem) => ({ file, ...problem })),
  );
  for (const { file, line, message } of problems) {
    console.error(`${file}:${String(line)}: ${message} (ADR-0010)`);
  }
  if (problems.length > 0) {
    process.exit(1);
  }
  console.log(`css-tokens: ${String(checked.length)} stylesheets use the design tokens`);
}

if (process.argv[1] !== undefined && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main();
}
