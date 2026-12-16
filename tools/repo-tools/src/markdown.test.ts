import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { parseFrontMatter } from "./frontmatter.ts";
import { extractLinks, githubSlug, h2Sections, headingAnchors, isLocalLink } from "./markdown.ts";

describe("githubSlug", () => {
  test("matches the anchors GitHub generates", () => {
    assert.equal(githubSlug("Roadmap & milestones"), "roadmap--milestones");
    assert.equal(githubSlug("ADRs (the WHY)"), "adrs-the-why");
    assert.equal(githubSlug("Legacy design docs (`docs/legacy/`)"), "legacy-design-docs-docslegacy");
    assert.equal(
      githubSlug("Tools / calculators (F-D, tools was the planned MVP area)"),
      "tools--calculators-f-d-tools-was-the-planned-mvp-area",
    );
  });

  test("numbers duplicate headings", () => {
    assert.deepEqual(
      [...headingAnchors("# A\n## Notes\n## Notes\n```\n# Not a heading\n```\n")],
      ["a", "notes", "notes-1"],
    );
  });
});

describe("extractLinks", () => {
  test("finds inline links and images with line numbers", () => {
    assert.deepEqual(extractLinks('---\nx: [a](b)\n---\n[one](a.md) ![img](i.png "t")\n[two](<b c.md>)'), [
      { target: "a.md", line: 4 },
      { target: "i.png", line: 4 },
      { target: "b c.md", line: 5 },
    ]);
  });

  test("classifies external links", () => {
    assert.equal(isLocalLink("https://example.com"), false);
    assert.equal(isLocalLink("mailto:a@example.com"), false);
    assert.equal(isLocalLink("../adr/README.md#x"), true);
    assert.equal(isLocalLink("#section"), true);
  });
});

describe("parseFrontMatter", () => {
  test("parses scalars, lists, nulls, quotes, and comments", () => {
    const result = parseFrontMatter(
      '---\nid: X-1\ntitle: "A # B"\nrelated: [A, B]  # note\nempty: []\nspec: null\n---\n',
    );
    assert.ok(result?.ok);
    assert.deepEqual(Object.fromEntries(result.frontMatter.fields), {
      id: "X-1",
      title: "A # B",
      related: ["A", "B"],
      empty: [],
      spec: null,
    });
  });

  test("returns null without front matter and reports bad lines", () => {
    assert.equal(parseFrontMatter("# Title\n"), null);
    assert.deepEqual(parseFrontMatter("---\nid: A\nid: B\n- item\n---\n"), {
      ok: false,
      problems: [
        { line: 3, message: "duplicate field `id`" },
        { line: 4, message: "expected `key: value`, found `- item`" },
      ],
    });
  });
});

describe("h2Sections", () => {
  test("lists level-2 sections with whether they have content, ignoring fenced headings", () => {
    const text =
      "---\nid: M1\n---\n# Title\n\n## Goal\nShip it.\n\n## Empty\n\n### Sub\n## Code\n```\n## Not a heading\n```\n## Last\n";
    assert.deepEqual(h2Sections(text), [
      { title: "Goal", line: 6, hasContent: true },
      { title: "Empty", line: 9, hasContent: true },
      { title: "Code", line: 12, hasContent: true },
      { title: "Last", line: 16, hasContent: false },
    ]);
  });
});
