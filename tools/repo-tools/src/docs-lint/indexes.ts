import { existsSync } from "node:fs";
import path from "node:path";
import type { Artifact } from "./artifacts.ts";
import type { Problem } from "./problem.ts";

/** Every artifact must have a row in its index that links to it and shows its current status. */
export function checkIndexes(
  root: string,
  artifacts: Artifact[],
  read: (f: string) => string,
  problems: Problem[],
): void {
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
