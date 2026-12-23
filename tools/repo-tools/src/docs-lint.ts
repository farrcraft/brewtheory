/**
 * Docs lint (ADR-0005 Decision 5, ADR-0001 follow-ups). Checks that:
 * - specs, ADRs, plans, milestones, and the vision have valid front matter (required fields, allowed statuses, dates,
 *   ids that match the file name, references to artifacts that exist);
 * - every spec, ADR, plan, and milestone appears in its directory index with its current status;
 * - closed plans and milestones live in their directory's `completed/` subdirectory, and open ones don't;
 * - specs and milestones have every section their template requires, each with content ("n/a" and a reason counts);
 * - relative links and their `#anchors` resolve.
 *
 * Each rule is a file in `docs-lint/`; the artifact kinds they apply to are in `docs-lint/kinds.ts`.
 *
 * Usage: `node tools/repo-tools/src/docs-lint.ts [repo root]` (run by `just docs-lint`).
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import { collectArtifacts } from "./docs-lint/artifacts.ts";
import { checkFrontMatter } from "./docs-lint/front-matter-rules.ts";
import { checkIndexes } from "./docs-lint/indexes.ts";
import type { CheckContext } from "./docs-lint/kinds.ts";
import { checkLinks, linkedDocs } from "./docs-lint/links.ts";
import type { Problem } from "./docs-lint/problem.ts";
import { checkSections } from "./docs-lint/sections.ts";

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

  for (const file of linkedDocs(root)) {
    checkLinks(root, file, read(file), read, problems);
  }

  return problems.sort((a, b) => a.file.localeCompare(b.file) || a.line - b.line);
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
