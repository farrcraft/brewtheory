import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, test } from "node:test";
import { lintDocs } from "./docs-lint.ts";

const ADR = `---
id: ADR-0001
title: Record decisions
status: accepted
date: 2026-12-14
deciders: [Owner]
supersedes: null
superseded_by: null
related: []
---

# ADR-0001: Record decisions

## Context
See the [process](../process.md#the-rules).
`;

const ADR_INDEX = `# ADRs

| ID | Title | Status |
|---|---|---|
| [ADR-0001](0001-record-decisions.md) | Record decisions | accepted |
`;

const PLAN = `---
id: PLAN-0001
title: Skeleton
status: in-progress
created: 2026-12-14
updated: 2026-12-15
spec: null   # infrastructure
milestone: M0
adrs: [ADR-0001]
---

# PLAN-0001
`;

const PLAN_INDEX = `| ID | Status |
|---|---|
| [PLAN-0001](0001-skeleton.md) | in-progress |
`;

const MILESTONE = `---
id: M0
title: Foundations
status: active
---

# M0: Foundations

## Goal
Know what we're building.

## Exit criteria
- [ ] A vision

## Specs
n/a: M0 has no specs.

## Key ADRs needed
- ADR-0001

## Later
- Calculators (M1)

## Not doing
n/a: nothing ruled out yet.

## Notes / risks
- Scope creep
`;

let root: string;

function write(file: string, content: string): void {
  const target = path.join(root, file);
  mkdirSync(path.dirname(target), { recursive: true });
  writeFileSync(target, content);
}

function messages(): string[] {
  return lintDocs(root).map((p) => `${p.file}:${String(p.line)}: ${p.message}`);
}

beforeEach(() => {
  root = mkdtempSync(path.join(tmpdir(), "docs-lint-"));
  write("docs/adr/0001-record-decisions.md", ADR);
  write("docs/adr/README.md", ADR_INDEX);
  write("docs/plans/0001-skeleton.md", PLAN);
  write("docs/plans/README.md", PLAN_INDEX);
  write("docs/roadmap/M0-foundations.md", MILESTONE);
  write("docs/roadmap/README.md", "| [M0](M0-foundations.md) | active |\n");
  write("docs/process.md", "# Process\n\n## The rules\n");
  write("README.md", "See [docs](docs/process.md) and [the web](https://example.com).\n");
});

afterEach(() => {
  rmSync(root, { recursive: true, force: true });
});

describe("lintDocs", () => {
  test("accepts a consistent docs tree", () => {
    assert.deepEqual(messages(), []);
  });

  test("rejects a status outside the allowed set (PC-7e)", () => {
    write("docs/adr/0001-record-decisions.md", ADR.replace("status: accepted", "status: approved"));
    assert.deepEqual(messages(), [
      "docs/adr/0001-record-decisions.md:4: `status` must be one of: proposed, accepted, rejected, deprecated, superseded",
      "docs/adr/README.md:5: the row for ADR-0001 must show its status `approved`",
    ]);
  });

  test("rejects missing, unknown, and malformed fields", () => {
    write(
      "docs/plans/0001-skeleton.md",
      PLAN.replace("title: Skeleton\n", "").replace("created: 2026-12-14", "created: 2026-02-30\nowner: me"),
    );
    assert.deepEqual(messages(), [
      "docs/plans/0001-skeleton.md:1: missing required field `title`",
      "docs/plans/0001-skeleton.md:4: `created` is not a real date",
      "docs/plans/0001-skeleton.md:5: unknown field `owner` for a plan",
    ]);
  });

  test("requires the id to match the file name and references to exist", () => {
    write(
      "docs/plans/0001-skeleton.md",
      PLAN.replace("id: PLAN-0001", "id: PLAN-0002").replace("[ADR-0001]", "[ADR-0001, ADR-0009]"),
    );
    assert.deepEqual(messages(), [
      "docs/plans/0001-skeleton.md:2: `id` must be `PLAN-0001` to match the file name",
      "docs/plans/0001-skeleton.md:9: `adrs` `ADR-0009` does not exist",
    ]);
  });

  test("requires a superseded artifact to name its replacement", () => {
    write("docs/adr/0001-record-decisions.md", ADR.replace("status: accepted", "status: superseded"));
    write("docs/adr/README.md", ADR_INDEX.replace("| accepted |", "| superseded |"));
    assert.deepEqual(messages(), [
      "docs/adr/0001-record-decisions.md:8: a superseded artifact must name its replacement in `superseded_by`",
    ]);
  });

  test("requires every artifact in its index", () => {
    write("docs/adr/README.md", "# ADRs\n");
    assert.deepEqual(messages(), [
      "docs/adr/README.md:1: ADR-0001 (0001-record-decisions.md) is missing from this index",
    ]);
  });

  test("accepts closed plans and milestones in completed/, linked from the index", () => {
    rmSync(path.join(root, "docs/plans/0001-skeleton.md"));
    write("docs/plans/completed/0001-skeleton.md", PLAN.replace("status: in-progress", "status: done"));
    write("docs/plans/README.md", "| [PLAN-0001](completed/0001-skeleton.md) | done |\n");
    rmSync(path.join(root, "docs/roadmap/M0-foundations.md"));
    write("docs/roadmap/completed/M0-foundations.md", MILESTONE.replace("status: active", "status: done"));
    write("docs/roadmap/README.md", "| [M0](completed/M0-foundations.md) | done |\n");
    assert.deepEqual(messages(), []);
  });

  test("requires closed plans and milestones in completed/, and only those", () => {
    write("docs/plans/0001-skeleton.md", PLAN.replace("status: in-progress", "status: abandoned"));
    write("docs/plans/README.md", PLAN_INDEX.replace("| in-progress |", "| abandoned |"));
    rmSync(path.join(root, "docs/roadmap/M0-foundations.md"));
    write("docs/roadmap/completed/M0-foundations.md", MILESTONE);
    write("docs/roadmap/README.md", "| [M0](completed/M0-foundations.md) | active |\n");
    assert.deepEqual(messages(), [
      "docs/plans/0001-skeleton.md:1: this plan is `abandoned`, so it belongs in docs/plans/completed/",
      "docs/roadmap/completed/M0-foundations.md:1: this milestone is `active`, so it belongs in docs/roadmap/",
    ]);
  });

  test("requires the index row to link to the artifact's actual location", () => {
    rmSync(path.join(root, "docs/plans/0001-skeleton.md"));
    write("docs/plans/completed/0001-skeleton.md", PLAN.replace("status: in-progress", "status: done"));
    write("docs/plans/README.md", PLAN_INDEX.replace("| in-progress |", "| done |"));
    assert.deepEqual(messages(), [
      "docs/plans/README.md:1: PLAN-0001 (completed/0001-skeleton.md) is missing from this index",
      "docs/plans/README.md:3: broken link `0001-skeleton.md`: docs/plans/0001-skeleton.md does not exist",
    ]);
  });

  test("rejects unrecognized file names in artifact directories", () => {
    write("docs/adr/notes.md", "# Notes\n");
    assert.deepEqual(messages(), ["docs/adr/notes.md:1: not a ADR file name (expected e.g. `0001-short-title.md`)"]);
  });

  test("reports broken links and anchors, ignoring code and external links", () => {
    write(
      "docs/process.md",
      "# Process\n\n[gone](missing.md) and [bad anchor](#nope) and `[code](nowhere.md)`\n\n```\n[fenced](nowhere.md)\n```\n",
    );
    assert.deepEqual(messages(), [
      "docs/adr/0001-record-decisions.md:15: broken link `../process.md#the-rules`: no heading #the-rules",
      "docs/process.md:3: broken link `missing.md`: docs/missing.md does not exist",
      "docs/process.md:3: broken link `#nope`: no heading #nope",
    ]);
  });

  test("requires every template section, each with content", () => {
    write(
      "docs/roadmap/M0-foundations.md",
      MILESTONE.replace("## Not doing\nn/a: nothing ruled out yet.\n", "").replace("- Calculators (M1)\n", ""),
    );
    assert.deepEqual(messages(), [
      'docs/roadmap/M0-foundations.md:1: missing required section `## Not doing` (write "n/a" and why if it doesn\'t apply)',
      'docs/roadmap/M0-foundations.md:21: section `## Later` is empty (write "n/a" and why if it doesn\'t apply)',
    ]);
  });

  test("allows the backlog beside the milestones", () => {
    write("docs/roadmap/backlog.md", "# Backlog\n\n- An idea, from [M0](M0-foundations.md#later)\n");
    assert.deepEqual(messages(), []);
  });

  test("skips read-only legacy docs", () => {
    write("docs/legacy/old.md", "[gone](missing.md)\n");
    assert.deepEqual(messages(), []);
  });
});
