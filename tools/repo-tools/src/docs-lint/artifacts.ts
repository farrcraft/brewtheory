/** Finds the docs artifacts, and checks their file names, ids, and placement. */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { type FrontMatterValue, parseFrontMatter } from "../frontmatter.ts";
import { type ArtifactKind, COMPLETED_DIR, KINDS } from "./kinds.ts";
import type { Problem } from "./problem.ts";

export interface Artifact {
  kind: ArtifactKind;
  file: string;
  id: string;
  status: FrontMatterValue | undefined;
}

export function collectArtifacts(root: string, problems: Problem[]): Artifact[] {
  const artifacts = KINDS.flatMap((kind) => artifactsOfKind(root, kind, problems));
  checkUniqueIds(artifacts, problems);
  return artifacts;
}

function artifactsOfKind(root: string, kind: ArtifactKind, problems: Problem[]): Artifact[] {
  const artifacts: Artifact[] = [];
  const dirs = kind.completedStatuses === undefined ? [kind.dir] : [kind.dir, `${kind.dir}/${COMPLETED_DIR}`];
  for (const dir of dirs) {
    for (const name of markdownNames(path.join(root, dir))) {
      const file = `${dir}/${name}`;
      const match = kind.file.exec(name);
      if (!match) {
        // `docs/` itself holds more than the vision; artifact directories hold only artifacts and their index.
        if (kind.dir !== "docs" && file !== kind.index && !(kind.otherFiles ?? []).includes(file)) {
          problems.push({ file, line: 1, message: `not a ${kind.name} file name (expected e.g. ${example(kind)})` });
        }
        continue;
      }
      const parsed = parseFrontMatter(readFileSync(path.join(root, file), "utf8"));
      const status = parsed?.ok ? parsed.frontMatter.fields.get("status") : undefined;
      checkPlacement(kind, file, status, dir !== kind.dir, problems);
      artifacts.push({ kind, file, id: kind.id(match[1] ?? ""), status });
    }
  }
  return artifacts;
}

/** The Markdown files directly in `dir`, sorted; none if it doesn't exist. */
function markdownNames(dir: string): string[] {
  return existsSync(dir)
    ? readdirSync(dir)
        .filter((name) => name.endsWith(".md"))
        .sort()
    : [];
}

function checkUniqueIds(artifacts: Artifact[], problems: Problem[]): void {
  const seen = new Map<string, string>();
  for (const { id, file } of artifacts) {
    if (id === "") {
      continue;
    }
    const other = seen.get(id);
    if (other !== undefined) {
      problems.push({ file, line: 1, message: `${id} is also used by ${other}` });
    }
    seen.set(id, file);
  }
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
