/** Markdown helpers for the docs lint: links and GitHub-style heading anchors. */

export interface MarkdownLink {
  target: string;
  /** 1-based line number. */
  line: number;
}

/** Inline links and images (`[text](target)`), outside fenced code blocks and inline code. */
export function extractLinks(text: string): MarkdownLink[] {
  const links: MarkdownLink[] = [];
  for (const { content, line } of proseLines(text)) {
    const withoutCode = content.replace(/`+[^`]*`+/g, "");
    for (const match of withoutCode.matchAll(/\]\(\s*(?:<([^>]+)>|([^)\s]+))(?:\s+"[^"]*")?\s*\)/g)) {
      const target = match[1] ?? match[2];
      if (target !== undefined) {
        links.push({ target, line });
      }
    }
  }
  return links;
}

/** Whether a link points somewhere this lint can check (a relative path or an in-page anchor). */
export function isLocalLink(target: string): boolean {
  return !/^[a-z][a-z0-9+.-]*:/i.test(target) && !target.startsWith("//");
}

/** The anchors GitHub generates for a document's headings, including `-1`, `-2` suffixes for duplicates. */
export function headingAnchors(text: string): Set<string> {
  const anchors = new Set<string>();
  const counts = new Map<string, number>();
  for (const { content } of proseLines(text)) {
    const heading = /^#{1,6}\s+(.*?)\s*#*\s*$/.exec(content);
    if (!heading) {
      continue;
    }
    const slug = githubSlug(heading[1] ?? "");
    const seen = counts.get(slug) ?? 0;
    anchors.add(seen === 0 ? slug : `${slug}-${String(seen)}`);
    counts.set(slug, seen + 1);
  }
  return anchors;
}

/**
 * GitHub's heading slug: lowercase, drop inline markup and punctuation (keeping letters, numbers, `_`, `-`, and
 * spaces), then turn each space into `-`.
 */
export function githubSlug(heading: string): string {
  return heading
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/`/g, "")
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\p{M} _-]/gu, "")
    .replace(/ /g, "-");
}

/** Lines outside fenced code blocks and outside the front matter. */
function* proseLines(text: string): Generator<{ content: string; line: number }> {
  const lines = text.split(/\r?\n/);
  let start = 0;
  if (lines[0] === "---") {
    const end = lines.indexOf("---", 1);
    start = end === -1 ? 0 : end + 1;
  }
  let fence: string | null = null;
  for (let i = start; i < lines.length; i += 1) {
    const content = lines[i] ?? "";
    const marker = /^\s*(```+|~~~+)/.exec(content)?.[1];
    if (marker !== undefined) {
      if (fence === null) {
        fence = marker;
      } else if (marker.startsWith(fence)) {
        fence = null;
      }
      continue;
    }
    if (fence === null) {
      yield { content, line: i + 1 };
    }
  }
}
