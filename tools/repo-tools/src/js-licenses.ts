/**
 * JS license check (ADR-0005 Decision 6): every installed package, dev tools included, must use a license from the
 * allowlist in `js-licenses.json`, or have an exception there with a reason. The policy mirrors `deny.toml`.
 *
 * Usage: `node tools/repo-tools/src/js-licenses.ts` (run by `just deps`).
 */
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

export interface Policy {
  allow: string[];
  exceptions: { package: string; license: string; reason: string }[];
}

export interface InstalledPackage {
  name: string;
  versions: string[];
  license: string;
}

/** An installed package, and the folder of each version. */
export interface PackageFiles extends InstalledPackage {
  paths: string[];
}

/**
 * Whether an SPDX license expression is satisfied by the allowlist: `OR` needs one allowed side, `AND` needs both.
 * `WITH` clauses and unknown or malformed expressions must match an allowed entry exactly.
 */
export function isAllowed(expression: string, allow: readonly string[]): boolean {
  const tokens = expression.match(/\(|\)|[^\s()]+/g) ?? [];
  let position = 0;

  const parseOr = (): boolean | null => {
    let result = parseAnd();
    while (tokens[position]?.toUpperCase() === "OR") {
      position += 1;
      const right = parseAnd();
      result = result === null || right === null ? null : result || right;
    }
    return result;
  };
  const parseAnd = (): boolean | null => {
    let result = parseTerm();
    while (tokens[position]?.toUpperCase() === "AND") {
      position += 1;
      const right = parseTerm();
      result = result === null || right === null ? null : result && right;
    }
    return result;
  };
  const parseTerm = (): boolean | null => {
    const token = tokens[position];
    if (token === undefined) {
      return null;
    }
    position += 1;
    if (token === "(") {
      const inner = parseOr();
      if (tokens[position] !== ")") {
        return null;
      }
      position += 1;
      return inner;
    }
    if (token === ")") {
      return null;
    }
    if (tokens[position]?.toUpperCase() === "WITH") {
      const exception = tokens[position + 1];
      position += 2;
      return exception === undefined ? null : allow.includes(`${token} WITH ${exception}`);
    }
    return allow.includes(token);
  };

  const result = parseOr();
  if (result === null || position !== tokens.length) {
    return allow.includes(expression.trim());
  }
  return result;
}

export function checkLicenses(packages: InstalledPackage[], policy: Policy): string[] {
  const problems: string[] = [];
  const usedExceptions = new Set<string>();
  for (const pkg of packages) {
    if (isAllowed(pkg.license, policy.allow)) {
      continue;
    }
    const exception = policy.exceptions.find((e) => e.package === pkg.name && e.license === pkg.license);
    if (exception) {
      usedExceptions.add(`${exception.package}\u0000${exception.license}`);
      continue;
    }
    problems.push(
      `${pkg.name}@${pkg.versions.join(", ")} uses ${pkg.license}, which is not allowed (add an exception with a reason to js-licenses.json only if ADR-0005's policy permits it)`,
    );
  }
  for (const exception of policy.exceptions) {
    if (exception.reason.trim() === "") {
      problems.push(`the exception for ${exception.package} (${exception.license}) has no reason`);
    }
    if (!usedExceptions.has(`${exception.package}\u0000${exception.license}`)) {
      problems.push(`the exception for ${exception.package} (${exception.license}) is unused; remove it`);
    }
  }
  return problems;
}

/**
 * The installed packages of the workspace's root, or of the packages that `filter` selects (`--recursive` is all of them), within
 * `scope`. Callers pass fixed options only, never input.
 */
export function installedPackages(root: string, filter = "", scope = ""): PackageFiles[] {
  // pnpm is a .cmd shim on Windows, which only a shell can run. The command has no input in it, so the shell is safe.
  const result = spawnSync(`pnpm ${filter} licenses list --json ${scope}`, {
    cwd: root,
    encoding: "utf8",
    shell: true,
    maxBuffer: 64 * 1024 * 1024,
  });
  if (result.status !== 0) {
    throw new Error(`\`pnpm licenses list\` failed:\n${result.stderr}`);
  }
  const byLicense = JSON.parse(result.stdout) as Record<string, Omit<PackageFiles, "license">[]>;
  return Object.entries(byLicense).flatMap(([license, packages]) =>
    packages.map(({ name, versions, paths }) => ({ name, versions, paths, license })),
  );
}

function main(): void {
  const here = path.dirname(fileURLToPath(import.meta.url));
  const root = path.resolve(here, "../../..");
  const policy = JSON.parse(readFileSync(path.join(here, "../js-licenses.json"), "utf8")) as Policy;
  const packages = installedPackages(root, "--recursive");
  const problems = checkLicenses(packages, policy);
  for (const problem of problems) {
    console.error(`error: ${problem}`);
  }
  if (problems.length > 0) {
    process.exitCode = 1;
  } else {
    console.log(`js licenses: ok (${String(packages.length)} packages)`);
  }
}

if (process.argv[1] !== undefined && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main();
}
