/**
 * The UI's import rule (ADR-0008 Decision 4): features don't import each other, and shared code never imports a
 * feature. `eslint.config.js` turns this into the ESLint rule `structure/feature-imports`.
 */
import path from "node:path";

/**
 * Checks one import. `file` is the importing file's path from the UI's `src/`, with `/` separators, and `source` is
 * the import specifier. `isFolder` tells whether a path from `src/` is a folder. Returns the problem, or `null`.
 */
export function featureImportProblem(
  file: string,
  source: string,
  isFolder: (relative: string) => boolean,
): string | null {
  // The UI has no path aliases, so anything that isn't relative is a package.
  if (!source.startsWith(".")) {
    return null;
  }
  const target = path.posix.normalize(path.posix.join(path.posix.dirname(file), source));

  const targetFeature = uiFeature(target);
  if (targetFeature !== null && file.includes("/")) {
    const ownFeature = uiFeature(file);
    if (ownFeature === null) {
      return `shared code can't import the feature \`${targetFeature}\`; only the files directly in src/ compose features`;
    }
    return ownFeature === targetFeature ? null : betweenFeatures(ownFeature, targetFeature, "components/ or commands/");
  }

  const targetClient = commandFeature(target, isFolder);
  const ownClient = commandFeature(file, isFolder);
  if (targetClient !== null && ownClient !== null && ownClient !== targetClient) {
    return betweenFeatures(ownClient, targetClient, "commands/");
  }
  return null;
}

function betweenFeatures(own: string, other: string, shared: string): string {
  return `the feature \`${own}\` can't import the feature \`${other}\`; move what they share to ${shared}`;
}

/** The feature a path under `features/` belongs to: a folder, or a feature that is still one file. */
function uiFeature(relative: string): string | null {
  const [area, name] = relative.split("/");
  return area === "features" && name !== undefined ? (name.split(".")[0] ?? null) : null;
}

/** The feature whose command client a path belongs to: a folder in `commands/`. Files directly in it are shared. */
function commandFeature(relative: string, isFolder: (relative: string) => boolean): string | null {
  const [area, name] = relative.split("/");
  return area === "commands" && name !== undefined && isFolder(`commands/${name}`) ? name : null;
}
