/** The crates that end up in the app, from `cargo metadata`. */
import { spawnSync } from "node:child_process";
import path from "node:path";
import type { Shipped } from "./texts.ts";

/** The part of `cargo metadata --format-version 1` that we read. */
export interface CargoMetadata {
  packages: {
    id: string;
    name: string;
    version: string;
    license: string | null;
    repository: string | null;
    /** `null` for the crates of this workspace. */
    source: string | null;
    manifest_path: string;
    targets: { kind: string[] }[];
  }[];
  resolve: { nodes: { id: string; deps: { pkg: string; dep_kinds: { kind: string | null }[] }[] }[] };
}

/**
 * Everything that `root` links, directly or not. Build and dev dependencies aren't in the app, and neither are procedural
 * macros or what only they use, because those run in the compiler.
 */
export function shippedCrates({ packages, resolve }: CargoMetadata, root: string): Shipped[] {
  const byId = new Map(packages.map((each) => [each.id, each]));
  const dependencies = new Map(resolve.nodes.map(({ id, deps }) => [id, deps]));
  const start = packages.find(({ name, source }) => name === root && source === null);
  if (start === undefined) throw new Error(`the workspace has no crate ${root}`);

  const found = new Set([start]);
  // A set's iteration includes what is added on the way.
  for (const { id } of found) {
    for (const { pkg, dep_kinds } of dependencies.get(id) ?? []) {
      const dependency = byId.get(pkg);
      const isLinked = dep_kinds.some(({ kind }) => kind === null);
      const isMacro = dependency?.targets.some(({ kind }) => kind.includes("proc-macro"));
      if (dependency !== undefined && isLinked && isMacro === false) found.add(dependency);
    }
  }
  return [...found]
    .filter(({ source }) => source !== null)
    .map(({ name, version, license, repository, manifest_path }) => ({
      name,
      version,
      license: license ?? "",
      repository,
      source: `https://crates.io/crates/${name}/${version}`,
      folder: path.dirname(manifest_path),
    }));
}

/** Runs `cargo metadata`, which downloads the crates if it has to, because their license texts are in them. */
export function cargoMetadata(root: string, targets: readonly string[]): CargoMetadata {
  const args = ["metadata", "--format-version", "1", "--locked"];
  const result = spawnSync("cargo", [...args, ...targets.flatMap((target) => ["--filter-platform", target])], {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 256 * 1024 * 1024,
  });
  if (result.status !== 0) {
    throw new Error(`\`cargo metadata\` failed:\n${result.error?.message ?? result.stderr}`);
  }
  return JSON.parse(result.stdout) as CargoMetadata;
}
