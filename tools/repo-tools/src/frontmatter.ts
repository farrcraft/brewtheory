/**
 * A deliberately small front-matter reader for docs artifacts.
 *
 * Artifact front matter is flat: `key: value` lines, where a value is `null`, an inline list (`[A, B]`), or a scalar
 * (optionally quoted). A ` #` comment may follow a value. Anything else is reported as an error, which keeps the
 * format simple enough to check without a YAML dependency.
 */

export type FrontMatterValue = string | string[] | null;

export interface FrontMatter {
  /** Parsed fields, in file order. */
  fields: Map<string, FrontMatterValue>;
  /** 1-based line number of each field, for error messages. */
  lines: Map<string, number>;
}

export interface ParseProblem {
  line: number;
  message: string;
}

export type ParseResult = { ok: true; frontMatter: FrontMatter } | { ok: false; problems: ParseProblem[] };

const FIELD = /^([a-z_][a-z0-9_]*):(?:\s+(.*))?$/;

/** Returns `null` when the document has no front matter at all. */
export function parseFrontMatter(text: string): ParseResult | null {
  const lines = text.split(/\r?\n/);
  if (lines[0] !== "---") {
    return null;
  }
  const end = lines.indexOf("---", 1);
  if (end === -1) {
    return { ok: false, problems: [{ line: 1, message: "front matter is not closed with a `---` line" }] };
  }

  const fields = new Map<string, FrontMatterValue>();
  const fieldLines = new Map<string, number>();
  const problems: ParseProblem[] = [];
  lines.slice(1, end).forEach((raw, index) => {
    const line = index + 2;
    const content = stripComment(raw).trimEnd();
    if (content === "") {
      return;
    }
    const match = FIELD.exec(content);
    if (!match) {
      problems.push({ line, message: `expected \`key: value\`, found \`${raw}\`` });
      return;
    }
    const [, key = "", value = ""] = match;
    if (fields.has(key)) {
      problems.push({ line, message: `duplicate field \`${key}\`` });
      return;
    }
    const parsed = parseValue(value.trim());
    if (parsed instanceof Error) {
      problems.push({ line, message: `field \`${key}\`: ${parsed.message}` });
      return;
    }
    fields.set(key, parsed);
    fieldLines.set(key, line);
  });

  return problems.length > 0 ? { ok: false, problems } : { ok: true, frontMatter: { fields, lines: fieldLines } };
}

/** Removes a trailing ` # comment`, ignoring `#` inside quotes. */
function stripComment(line: string): string {
  let quote: string | null = null;
  for (let i = 0; i < line.length; i += 1) {
    const char = line.charAt(i);
    if (quote !== null) {
      if (char === quote) {
        quote = null;
      }
    } else if (char === '"' || char === "'") {
      quote = char;
    } else if (char === "#" && (i === 0 || /\s/.test(line.charAt(i - 1)))) {
      return line.slice(0, i);
    }
  }
  return line;
}

function parseValue(value: string): FrontMatterValue | Error {
  if (value === "" || value === "null" || value === "~") {
    return null;
  }
  if (value.startsWith("[")) {
    if (!value.endsWith("]")) {
      return new Error("an inline list must end with `]`");
    }
    const inner = value.slice(1, -1).trim();
    if (inner === "") {
      return [];
    }
    const items = inner.split(",").map((item) => unquote(item.trim()));
    return items.some((item) => item === "") ? new Error("an inline list has an empty item") : items;
  }
  return unquote(value);
}

function unquote(value: string): string {
  const first = value.charAt(0);
  if ((first === '"' || first === "'") && value.length >= 2 && value.endsWith(first)) {
    return value.slice(1, -1);
  }
  return value;
}
