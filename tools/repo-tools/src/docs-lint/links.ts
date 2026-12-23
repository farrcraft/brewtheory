/** Finds the Markdown files whose links are checked, and checks that their links and anchors resolve. */
import { existsSync, readdirSync, statSync } from "node:fs";
import path from "node:path";
import { extractLinks, headingAnchors, isLocalLink } from "../markdown.ts";
import type { Problem } from "./problem.ts";

/** Markdown files outside `docs/` whose links are checked too. */
const ROOT_DOCS = ["README.md", "CLAUDE.md"];

/** Read-only material whose links are history, not maintained docs (CLAUDE.md hard rules). */
const SKIPPED_DIRS = ["docs/legacy"];

/** Every Markdown file whose links are checked. */
export function linkedDocs(root: string): string[] {
  return [...ROOT_DOCS.filter((file) => existsSync(path.join(root, file))), ...walkMarkdown(root, "docs")];
}

export function checkLinks(
  root: string,
  file: string,
  content: string,
  read: (f: string) => string,
  problems: Problem[],
) {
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
