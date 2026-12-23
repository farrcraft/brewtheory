/** Checks an artifact's front matter against the rules of its kind. */
import { type FrontMatter, parseFrontMatter } from "../frontmatter.ts";
import type { Artifact } from "./artifacts.ts";
import type { CheckContext } from "./kinds.ts";
import type { Problem } from "./problem.ts";

export function checkFrontMatter(
  artifact: Artifact,
  content: string,
  context: CheckContext,
  problems: Problem[],
): void {
  const { kind, file } = artifact;
  const parsed = parseFrontMatter(content);
  if (parsed === null) {
    problems.push({ file, line: 1, message: `a ${kind.name} must start with front matter (see docs/templates/)` });
    return;
  }
  if (!parsed.ok) {
    problems.push(...parsed.problems.map((p) => ({ file, ...p })));
    return;
  }
  checkFields(artifact, parsed.frontMatter, context, problems);
  checkId(artifact, parsed.frontMatter, problems);
  checkDates(artifact, parsed.frontMatter, problems);
  checkSuperseded(artifact, parsed.frontMatter, problems);
}

/** Every field is known and valid, and none that the kind requires is missing. */
function checkFields(
  { kind, file }: Artifact,
  { fields, lines }: FrontMatter,
  context: CheckContext,
  problems: Problem[],
): void {
  for (const [key, rule] of Object.entries(kind.fields)) {
    const line = lines.get(key) ?? 1;
    if (!fields.has(key)) {
      if (rule.required) {
        problems.push({ file, line: 1, message: `missing required field \`${key}\`` });
      }
      continue;
    }
    const problem = rule.check(fields.get(key) ?? null, context);
    if (problem !== null) {
      problems.push({ file, line, message: `\`${key}\` ${problem}` });
    }
  }
  for (const key of fields.keys()) {
    if (!(key in kind.fields)) {
      problems.push({ file, line: lines.get(key) ?? 1, message: `unknown field \`${key}\` for a ${kind.name}` });
    }
  }
}

function checkId({ id, file }: Artifact, { fields, lines }: FrontMatter, problems: Problem[]): void {
  if (id !== "" && fields.has("id") && fields.get("id") !== id) {
    problems.push({ file, line: lines.get("id") ?? 1, message: `\`id\` must be \`${id}\` to match the file name` });
  }
}

function checkDates({ file }: Artifact, { fields, lines }: FrontMatter, problems: Problem[]): void {
  const created = fields.get("created");
  const updated = fields.get("updated");
  if (typeof created === "string" && typeof updated === "string" && updated < created) {
    problems.push({ file, line: lines.get("updated") ?? 1, message: "`updated` is earlier than `created`" });
  }
}

function checkSuperseded({ kind, file }: Artifact, { fields, lines }: FrontMatter, problems: Problem[]): void {
  const superseded = kind.supersededStatus !== undefined && fields.get("status") === kind.supersededStatus;
  if (superseded && fields.get("superseded_by") === null) {
    problems.push({
      file,
      line: lines.get("superseded_by") ?? 1,
      message: "a superseded artifact must name its replacement in `superseded_by`",
    });
  }
}
