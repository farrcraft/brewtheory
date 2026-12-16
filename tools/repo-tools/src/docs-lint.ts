/**
 * Docs lint (ADR-0005 Decision 5, ADR-0001 follow-ups). Checks that:
 * - specs, ADRs, plans, milestones, and the vision have valid front matter (required fields, allowed statuses, dates,
 *   ids that match the file name, references to artifacts that exist);
 * - every spec, ADR, plan, and milestone appears in its directory index with its current status;
 * - closed plans and milestones live in their directory's `completed/` subdirectory, and open ones don't;
 * - specs and milestones have every section their template requires, each with content ("n/a" and a reason counts);
 * - relative links and their `#anchors` resolve.
 *
 * Usage: `node tools/repo-tools/src/docs-lint.ts [repo root]` (run by `just docs-lint`).
 */
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import { type FrontMatterValue, parseFrontMatter } from "./frontmatter.ts";
import { extractLinks, h2Sections, headingAnchors, isLocalLink } from "./markdown.ts";

export interface Problem {
  /** Repo-relative path with `/` separators. */
  file: string;
  line: number;
  message: string;
}

type Check = (value: FrontMatterValue, context: CheckContext) => string | null;

interface CheckContext {
  ids: Set<string>;
}

interface FieldRule {
  required: boolean;
  check: Check;
}

interface ArtifactKind {
  name: string;
  /** Repo-relative directory holding the artifacts. */
  dir: string;
  /** Matches an artifact file name; the first group is the number used in its id. */
  file: RegExp;
  id: (number: string) => string;
  /** The directory index every artifact must appear in, or `null` when there is none. */
  index: string | null;
  fields: Record<string, FieldRule>;
  /** A status that requires a non-null `superseded_by`. */
  supersededStatus?: string;
  /** Statuses that close the artifact: it must then live in `<dir>/completed/`, and only then. */
  completedStatuses?: string[];
  /** The `##` sections its template requires (lifecycle.md: every section is filled in, or says "n/a" and why). */
  sections?: string[];
  /** Other files allowed in `dir` besides the artifacts and the index. */
  otherFiles?: string[];
}

/** The subdirectory of an artifact directory that holds closed artifacts (lifecycle.md). */
const COMPLETED_DIR = "completed";

const ADR_ID = /^ADR-\d{4}$/;
const SPEC_ID = /^SPEC-\d{4}$/;
const PLAN_ID = /^PLAN-\d{4}$/;
const MILESTONE_ID = /^M\d+$/;

const required = (check: Check): FieldRule => ({ required: true, check });
const optional = (check: Check): FieldRule => ({ required: false, check });

const text: Check = (value) => (typeof value === "string" && value.trim() !== "" ? null : "must be non-empty text");

const textList: Check = (value) => (Array.isArray(value) ? null : "must be a list, e.g. `[]` or `[A, B]`");

const oneOf =
  (...allowed: string[]): Check =>
  (value) =>
    typeof value === "string" && allowed.includes(value) ? null : `must be one of: ${allowed.join(", ")}`;

const date: Check = (value) => {
  if (typeof value !== "string" || !/^\d{4}-\d{2}-\d{2}$/.test(value)) {
    return "must be a date written YYYY-MM-DD";
  }
  const parsed = new Date(`${value}T00:00:00Z`);
  return !Number.isNaN(parsed.getTime()) && parsed.toISOString().startsWith(value) ? null : "is not a real date";
};

function checkRef(ref: string, patterns: RegExp[], context: CheckContext): string | null {
  if (!patterns.some((pattern) => pattern.test(ref))) {
    return `\`${ref}\` is not a valid artifact id`;
  }
  return context.ids.has(ref) ? null : `\`${ref}\` does not exist`;
}

const ref =
  (...patterns: RegExp[]): Check =>
  (value, context) =>
    typeof value === "string" ? checkRef(value, patterns, context) : "must be an artifact id";

const nullableRef =
  (...patterns: RegExp[]): Check =>
  (value, context) =>
    value === null ? null : ref(...patterns)(value, context);

const refList =
  (...patterns: RegExp[]): Check =>
  (value, context) => {
    if (!Array.isArray(value)) {
      return "must be a list of artifact ids, e.g. `[]` or `[ADR-0001]`";
    }
    const problems = value.map((item) => checkRef(item, patterns, context)).filter((p) => p !== null);
    return problems.length > 0 ? problems.join("; ") : null;
  };

export const KINDS: ArtifactKind[] = [
  {
    name: "ADR",
    dir: "docs/adr",
    file: /^(\d{4})-[a-z0-9-]+\.md$/,
    id: (n) => `ADR-${n}`,
    index: "docs/adr/README.md",
    supersededStatus: "superseded",
    fields: {
      id: required(text),
      title: required(text),
      status: required(oneOf("proposed", "accepted", "rejected", "deprecated", "superseded")),
      date: required(date),
      deciders: required(textList),
      supersedes: required(nullableRef(ADR_ID)),
      superseded_by: required(nullableRef(ADR_ID)),
      related: required(refList(ADR_ID, SPEC_ID, PLAN_ID)),
    },
  },
  {
    name: "spec",
    dir: "docs/specs",
    file: /^(\d{4})-[a-z0-9-]+\.md$/,
    id: (n) => `SPEC-${n}`,
    index: "docs/specs/README.md",
    supersededStatus: "superseded",
    fields: {
      id: required(text),
      title: required(text),
      status: required(oneOf("draft", "review", "accepted", "implemented", "superseded", "rejected")),
      created: required(date),
      updated: required(date),
      milestone: required(ref(MILESTONE_ID)),
      depends_on: required(refList(SPEC_ID)),
      adrs: required(refList(ADR_ID)),
      superseded_by: required(nullableRef(SPEC_ID)),
    },
    sections: [
      "Summary",
      "Problem / motivation",
      "Goals",
      "Later",
      "Not doing",
      "Users & scenarios",
      "Requirements",
      "Domain rules & calculations",
      "Acceptance criteria",
      "UX notes",
      "Data & interoperability",
      "Open questions",
      "Changelog",
    ],
  },
  {
    name: "plan",
    dir: "docs/plans",
    file: /^(\d{4})-[a-z0-9-]+\.md$/,
    id: (n) => `PLAN-${n}`,
    index: "docs/plans/README.md",
    completedStatuses: ["done", "abandoned"],
    fields: {
      id: required(text),
      title: required(text),
      status: required(oneOf("draft", "approved", "in-progress", "done", "abandoned")),
      created: required(date),
      updated: required(date),
      spec: required(nullableRef(SPEC_ID)),
      milestone: optional(ref(MILESTONE_ID)),
      adrs: required(refList(ADR_ID)),
    },
  },
  {
    name: "milestone",
    dir: "docs/roadmap",
    file: /^M(\d+)-[a-z0-9-]+\.md$/,
    id: (n) => `M${n}`,
    index: "docs/roadmap/README.md",
    completedStatuses: ["done"],
    fields: {
      id: required(text),
      title: required(text),
      status: required(oneOf("planned", "active", "done")),
      target: optional(text),
    },
    sections: ["Goal", "Exit criteria", "Specs", "Key ADRs needed", "Later", "Not doing", "Notes / risks"],
    otherFiles: ["docs/roadmap/backlog.md"],
  },
  {
    name: "vision",
    dir: "docs",
    file: /^vision\.md$/,
    id: () => "",
    index: null,
    fields: {
      title: required(text),
      status: required(oneOf("draft", "accepted")),
      updated: required(date),
    },
  },
];

/** Markdown files outside `docs/` whose links are checked too. */
const ROOT_DOCS = ["README.md", "CLAUDE.md"];

/** Read-only material whose links are history, not maintained docs (CLAUDE.md hard rules). */
const SKIPPED_DIRS = ["docs/legacy"];

interface Artifact {
  kind: ArtifactKind;
  file: string;
  id: string;
  status: FrontMatterValue | undefined;
}

export function lintDocs(root: string): Problem[] {
  const problems: Problem[] = [];
  const read = (file: string): string => readFileSync(path.join(root, file), "utf8");

  const artifacts = collectArtifacts(root, problems);
  const context: CheckContext = { ids: new Set(artifacts.map((a) => a.id).filter((id) => id !== "")) };

  for (const artifact of artifacts) {
    const content = read(artifact.file);
    checkFrontMatter(artifact, content, context, problems);
    checkSections(artifact, content, problems);
  }
  checkIndexes(root, artifacts, read, problems);

  const markdown = [...ROOT_DOCS.filter((file) => existsSync(path.join(root, file))), ...walkMarkdown(root, "docs")];
  for (const file of markdown) {
    checkLinks(root, file, read(file), read, problems);
  }

  return problems.sort((a, b) => a.file.localeCompare(b.file) || a.line - b.line);
}

function collectArtifacts(root: string, problems: Problem[]): Artifact[] {
  const artifacts: Artifact[] = [];
  const seen = new Map<string, string>();
  for (const kind of KINDS) {
    const dirs = kind.completedStatuses === undefined ? [kind.dir] : [kind.dir, `${kind.dir}/${COMPLETED_DIR}`];
    for (const dir of dirs) {
      if (!existsSync(path.join(root, dir))) {
        continue;
      }
      const completed = dir !== kind.dir;
      for (const name of readdirSync(path.join(root, dir))
        .filter((n) => n.endsWith(".md"))
        .sort()) {
        const file = `${dir}/${name}`;
        const match = kind.file.exec(name);
        if (!match) {
          // `docs/` itself holds more than the vision; artifact directories hold only artifacts and their index.
          if (kind.dir !== "docs" && file !== kind.index && !(kind.otherFiles ?? []).includes(file)) {
            problems.push({ file, line: 1, message: `not a ${kind.name} file name (expected e.g. ${example(kind)})` });
          }
          continue;
        }
        const id = kind.id(match[1] ?? "");
        const parsed = parseFrontMatter(readFileSync(path.join(root, file), "utf8"));
        const status = parsed?.ok ? parsed.frontMatter.fields.get("status") : undefined;
        if (id !== "") {
          const other = seen.get(id);
          if (other !== undefined) {
            problems.push({ file, line: 1, message: `${id} is also used by ${other}` });
          }
          seen.set(id, file);
        }
        checkPlacement(kind, file, status, completed, problems);
        artifacts.push({ kind, file, id, status });
      }
    }
  }
  return artifacts;
}

/** A closed artifact belongs in `completed/`; an open one belongs in the artifact directory itself. */
function checkPlacement(
  kind: ArtifactKind,
  file: string,
  status: FrontMatterValue | undefined,
  completed: boolean,
  problems: Problem[],
): void {
  if (kind.completedStatuses === undefined || typeof status !== "string") {
    return;
  }
  const closed = kind.completedStatuses.includes(status);
  if (closed && !completed) {
    problems.push({
      file,
      line: 1,
      message: `this ${kind.name} is \`${status}\`, so it belongs in ${kind.dir}/${COMPLETED_DIR}/`,
    });
  } else if (!closed && completed) {
    problems.push({ file, line: 1, message: `this ${kind.name} is \`${status}\`, so it belongs in ${kind.dir}/` });
  }
}

function example(kind: ArtifactKind): string {
  return kind.name === "milestone" ? "`M1-short-title.md`" : "`0001-short-title.md`";
}

function checkFrontMatter(artifact: Artifact, content: string, context: CheckContext, problems: Problem[]): void {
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
  const { fields, lines } = parsed.frontMatter;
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
  if (artifact.id !== "" && fields.has("id") && fields.get("id") !== artifact.id) {
    problems.push({
      file,
      line: lines.get("id") ?? 1,
      message: `\`id\` must be \`${artifact.id}\` to match the file name`,
    });
  }
  const created = fields.get("created");
  const updated = fields.get("updated");
  if (typeof created === "string" && typeof updated === "string" && updated < created) {
    problems.push({ file, line: lines.get("updated") ?? 1, message: "`updated` is earlier than `created`" });
  }
  if (kind.supersededStatus !== undefined && fields.get("status") === kind.supersededStatus) {
    if (fields.get("superseded_by") === null) {
      problems.push({
        file,
        line: lines.get("superseded_by") ?? 1,
        message: "a superseded artifact must name its replacement in `superseded_by`",
      });
    }
  }
}

/** Every section the template requires is present and not empty, so nothing is skipped silently. */
function checkSections(artifact: Artifact, content: string, problems: Problem[]): void {
  const { kind, file } = artifact;
  const sections = h2Sections(content);
  for (const title of kind.sections ?? []) {
    const section = sections.find((s) => s.title === title);
    if (section === undefined) {
      problems.push({
        file,
        line: 1,
        message: `missing required section \`## ${title}\` (write "n/a" and why if it doesn't apply)`,
      });
    } else if (!section.hasContent) {
      problems.push({
        file,
        line: section.line,
        message: `section \`## ${title}\` is empty (write "n/a" and why if it doesn't apply)`,
      });
    }
  }
}

/** Every artifact must have a row in its index that links to it and shows its current status. */
function checkIndexes(root: string, artifacts: Artifact[], read: (f: string) => string, problems: Problem[]): void {
  const indexes = new Map<string, string[]>();
  for (const artifact of artifacts) {
    const index = artifact.kind.index;
    if (index === null) {
      continue;
    }
    if (!existsSync(path.join(root, index))) {
      problems.push({ file: artifact.file, line: 1, message: `its index ${index} does not exist` });
      continue;
    }
    let lines = indexes.get(index);
    if (lines === undefined) {
      lines = read(index).split(/\r?\n/);
      indexes.set(index, lines);
    }
    const name = path.posix.relative(path.posix.dirname(index), artifact.file);
    const lineIndex = lines.findIndex((line) => line.trimStart().startsWith("|") && line.includes(`](${name})`));
    const row = lines[lineIndex];
    if (row === undefined) {
      problems.push({ file: index, line: 1, message: `${artifact.id} (${name}) is missing from this index` });
      continue;
    }
    const cells = row.split("|").map((cell) => cell.trim());
    if (typeof artifact.status === "string" && !cells.includes(artifact.status)) {
      problems.push({
        file: index,
        line: lineIndex + 1,
        message: `the row for ${artifact.id} must show its status \`${artifact.status}\``,
      });
    }
  }
}

function checkLinks(root: string, file: string, content: string, read: (f: string) => string, problems: Problem[]) {
  for (const link of extractLinks(content)) {
    if (!isLocalLink(link.target)) {
      continue;
    }
    const hash = link.target.indexOf("#");
    const targetPath = decodeURIComponent(hash === -1 ? link.target : link.target.slice(0, hash));
    const anchor = hash === -1 ? null : decodeURIComponent(link.target.slice(hash + 1));

    const resolved =
      targetPath === "" ? file : path.posix.normalize(path.posix.join(path.posix.dirname(file), targetPath));
    if (resolved.startsWith("../")) {
      problems.push({ file, line: link.line, message: `link \`${link.target}\` points outside the repository` });
      continue;
    }
    const absolute = path.join(root, resolved);
    if (!existsSync(absolute)) {
      problems.push({ file, line: link.line, message: `broken link \`${link.target}\`: ${resolved} does not exist` });
      continue;
    }
    if (anchor !== null && anchor !== "" && resolved.endsWith(".md") && statSync(absolute).isFile()) {
      if (!headingAnchors(read(resolved)).has(anchor)) {
        problems.push({ file, line: link.line, message: `broken link \`${link.target}\`: no heading #${anchor}` });
      }
    }
  }
}

function walkMarkdown(root: string, dir: string): string[] {
  if (SKIPPED_DIRS.includes(dir) || !existsSync(path.join(root, dir))) {
    return [];
  }
  const files: string[] = [];
  for (const entry of readdirSync(path.join(root, dir), { withFileTypes: true })) {
    const child = `${dir}/${entry.name}`;
    if (entry.isDirectory()) {
      files.push(...walkMarkdown(root, child));
    } else if (entry.name.endsWith(".md")) {
      files.push(child);
    }
  }
  return files.sort();
}

function main(): void {
  const root = path.resolve(process.argv[2] ?? path.join(path.dirname(fileURLToPath(import.meta.url)), "../../.."));
  const problems = lintDocs(root);
  for (const problem of problems) {
    console.error(`${problem.file}:${String(problem.line)}: ${problem.message}`);
  }
  if (problems.length > 0) {
    console.error(`docs lint: ${String(problems.length)} problem(s)`);
    process.exitCode = 1;
  } else {
    console.log("docs lint: ok");
  }
}

if (process.argv[1] !== undefined && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main();
}
