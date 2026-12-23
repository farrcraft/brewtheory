import { h2Sections } from "../markdown.ts";
import type { Artifact } from "./artifacts.ts";
import type { Problem } from "./problem.ts";

/** Every section the template requires is present and not empty, so nothing is skipped silently. */
export function checkSections(artifact: Artifact, content: string, problems: Problem[]): void {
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
