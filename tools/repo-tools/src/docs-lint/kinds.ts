/** The kinds of docs artifact, and the front matter and sections each one requires. */
import type { FrontMatterValue } from "../frontmatter.ts";

type Check = (value: FrontMatterValue, context: CheckContext) => string | null;

export interface CheckContext {
  ids: Set<string>;
}

interface FieldRule {
  required: boolean;
  check: Check;
}

export interface ArtifactKind {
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
export const COMPLETED_DIR = "completed";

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
