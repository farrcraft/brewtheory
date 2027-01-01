import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { after, describe, test } from "node:test";
import { shippedCrates, type CargoMetadata } from "./third-party/crates.ts";
import { ownTexts, thirdParty, type Config, type Shipped } from "./third-party/texts.ts";

describe("shippedCrates", () => {
  const crate = (name: string, kind = "lib", source: string | null = "registry") => ({
    id: name,
    name,
    version: "1.0.0",
    license: "MIT",
    repository: null,
    source,
    manifest_path: `/crates/${name}/Cargo.toml`,
    targets: [{ kind: [kind] }],
  });
  const uses = (id: string, ...deps: [pkg: string, kind: string | null][]) => ({
    id,
    deps: deps.map(([pkg, kind]) => ({ pkg, dep_kinds: [{ kind }] })),
  });
  const metadata: CargoMetadata = {
    packages: [
      crate("app", "lib", null),
      crate("core", "lib", null),
      crate("direct"),
      crate("indirect"),
      crate("macro", "proc-macro"),
      crate("only-in-macro"),
      crate("builds"),
      crate("tests"),
      crate("of-another-tool"),
    ],
    resolve: {
      nodes: [
        uses("app", ["core", null], ["direct", null], ["macro", null], ["builds", "build"], ["tests", "dev"]),
        uses("core", ["indirect", null]),
        uses("direct", ["indirect", null]),
        // Crates can depend on each other in a circle through dev dependencies.
        uses("indirect", ["direct", "dev"]),
        uses("macro", ["only-in-macro", null]),
      ],
    },
  };

  test("lists what the app links, and neither build tools, tests, macros, nor our own crates", () => {
    const names = shippedCrates(metadata, "app").map(({ name }) => name);
    assert.deepEqual(names.sort(), ["direct", "indirect"]);
  });

  test("says where a crate's files and source are", () => {
    const direct = shippedCrates(metadata, "app").find(({ name }) => name === "direct");
    assert.equal(direct?.folder, "/crates/direct");
    assert.equal(direct.source, "https://crates.io/crates/direct/1.0.0");
  });

  test("fails for a crate that isn't in the workspace", () => {
    assert.throws(() => shippedCrates(metadata, "direct"), /no crate direct/);
  });
});

describe("thirdParty", () => {
  const root = mkdtempSync(path.join(tmpdir(), "third-party-"));
  after(() => {
    rmSync(root, { recursive: true });
  });
  const MIT = "Permission is hereby granted. ".repeat(20).trim();
  const APACHE = "Terms and conditions. ".repeat(30).trim();

  /** A package with these files. */
  function shipped(name: string, files: Record<string, string>, more: Partial<Shipped> = {}): Shipped {
    const folder = path.join(root, name);
    mkdirSync(folder, { recursive: true });
    for (const [file, text] of Object.entries(files)) writeFileSync(path.join(folder, file), text);
    return { name, version: "1.0.0", license: "MIT", repository: null, source: `https://${name}`, folder, ...more };
  }
  const config = (more: Partial<Config> = {}): Config => ({ targets: [], missingTexts: [], bundled: [], ...more });
  writeFileSync(path.join(root, "listed.txt"), MIT);
  const entry = { license: "MIT", texts: ["listed.txt"], source: "" };

  test("reads license and notice files, whatever they are called", () => {
    const files = { "license-mit": MIT, "LICENCE.md": APACHE, NOTICE: "By A", "LICENSE.spdx": "no", "README.md": "no" };
    assert.deepEqual(ownTexts(shipped("names", files).folder).sort(), [MIT, APACHE, "By A"].sort());
  });

  test("sorts the packages by name and version, and keeps each text once", () => {
    const { packages, texts } = thirdParty(
      [
        shipped("zed", { LICENSE: `${MIT.replaceAll(". ", ".\r\n")}\r\n` }),
        shipped("b", { LICENSE: MIT }, { version: "10.0.0" }),
        shipped("b", { LICENSE: MIT }, { version: "9.0.0" }),
      ],
      config({ bundled: [{ name: "A font", license: "MIT", texts: ["listed.txt"], source: "" }] }),
      root,
    );
    assert.deepEqual(
      packages.map(({ name, version, texts: each }) => [name, version, each]),
      [
        ["A font", undefined, [0]],
        ["b", "9.0.0", [0]],
        ["b", "10.0.0", [0]],
        ["zed", "1.0.0", [1]],
      ],
    );
    assert.deepEqual(texts, [MIT, MIT.replaceAll(". ", ".\n")]);
  });

  test("fails when a shipped package has no license text, and names them all", () => {
    const packages = [shipped("none", {}), shipped("pointer", { LICENSE: "MIT OR Apache-2.0" })];
    assert.throws(() => thirdParty(packages, config(), root), /none 1\.0\.0 \(MIT\) has no .*\npointer 1\.0\.0/);
  });

  test("takes a missing text from the config, by repository or name", () => {
    const packages = [
      shipped("by-repository", {}, { repository: "https://a", license: "Zlib OR MIT" }),
      shipped("by-name", {}, { license: "MIT/Apache-2.0" }),
    ];
    const missingTexts = [
      { ...entry, repository: "https://a" },
      { ...entry, package: "by-name" },
    ];
    assert.deepEqual(thirdParty(packages, config({ missingTexts }), root).texts, [MIT]);
  });

  test("fails when a config entry is for another license, or isn't needed", () => {
    const missingTexts = [{ ...entry, repository: "https://a" }];
    const relicensed = shipped("relicensed", {}, { repository: "https://a", license: "ISC" });
    assert.throws(() => thirdParty([relicensed], config({ missingTexts }), root), /is under ISC, but .* of MIT/);
    const complete = shipped("complete", { LICENSE: MIT }, { repository: "https://a" });
    assert.throws(() => thirdParty([complete], config({ missingTexts }), root), /https:\/\/a, which isn't needed/);
  });
});
