/** Finds each shipped package's license texts, and puts the list together. */
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { isAllowed } from "../js-licenses.ts";
import type { ThirdParty, ThirdPartyPackage } from "./types.ts";

/** A package that ends up in the app. */
export interface Shipped {
  name: string;
  version: string;
  license: string;
  repository: string | null;
  /** Where its source code is published. */
  source: string;
  /** The package's own files. */
  folder: string;
}

/** `third-party.json`. */
export interface Config {
  targets: string[];
  missingTexts: { repository?: string; package?: string; license: string; texts: string[]; source: string }[];
  bundled: { name: string; version?: string; license: string; texts: string[]; source: string }[];
}

const LICENSE_FILE = /^(licen[cs]e|copying|copyright|notice|unlicense)/i;
/** Shorter files only name a license or its owner. The shortest license text, 0BSD's, has about 600 characters. */
const SHORTEST_LICENSE = 400;

const readText = (file: string) => readFileSync(file, "utf8").replaceAll("\r\n", "\n").trim();

/** The texts in the package's own license and notice files, or none if no file has a whole license. */
export function ownTexts(folder: string): string[] {
  const texts = readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && LICENSE_FILE.test(entry.name) && !entry.name.endsWith(".spdx"))
    .map(({ name }) => name)
    .sort()
    .map((name) => readText(path.join(folder, name)));
  return texts.some((text) => text.length >= SHORTEST_LICENSE) ? texts : [];
}

/**
 * The license list. Throws if a package has no license text, or if an entry in `missingTexts` is out of date, so that the
 * app can't be built with a list that is wrong.
 */
export function thirdParty(shipped: readonly Shipped[], config: Config, root: string): ThirdParty {
  const problems: string[] = [];
  const used = new Set<Config["missingTexts"][number]>();
  const texts = new Map<string, number>();
  const indexes = (found: readonly string[]) =>
    [...new Set(found)].map((text) => {
      const index = texts.get(text) ?? texts.size;
      texts.set(text, index);
      return index;
    });
  const listed = (files: readonly string[]) => files.map((file) => readText(path.join(root, file)));

  const textsOf = ({ name, version, license, repository, folder }: Shipped): string[] => {
    const own = ownTexts(folder);
    if (own.length > 0) return own;
    const entry = config.missingTexts.find((each) =>
      each.package === undefined ? each.repository === repository : each.package === name,
    );
    if (entry === undefined) {
      problems.push(`${name} ${version} (${license}) has no license text; add one to third-party.json`);
      return [];
    }
    used.add(entry);
    // Older crates write "MIT/Apache-2.0" for OR.
    if (!isAllowed(license.replaceAll("/", " OR "), [entry.license])) {
      problems.push(`${name} ${version} is under ${license}, but third-party.json has the text of ${entry.license}`);
    }
    return listed(entry.texts);
  };

  const byName = (a: ThirdPartyPackage, b: ThirdPartyPackage) =>
    a.name.localeCompare(b.name, "en") || (a.version ?? "").localeCompare(b.version ?? "", "en", { numeric: true });
  const packages = [
    ...config.bundled.map((each) => ({ ...each, texts: indexes(listed(each.texts)) })),
    ...shipped.map((each) => {
      const { name, version, license, source } = each;
      return { name, version, license, source, texts: indexes(textsOf(each)) };
    }),
  ].sort(byName);

  for (const entry of config.missingTexts) {
    if (!used.has(entry)) {
      problems.push(
        `third-party.json has a text for ${entry.package ?? entry.repository ?? "nothing"}, which isn't needed`,
      );
    }
  }
  if (problems.length > 0) throw new Error(`third-party licenses:\n${problems.join("\n")}`);
  return { packages, texts: [...texts.keys()] };
}
