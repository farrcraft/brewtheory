/** The app's screens. A new one is added here, with its path below. */
export type Screen = { name: "home" } | { name: "calculator"; id: string };

const HOME: Screen = { name: "home" };

/** The path of a screen (ADR-0011 Decision 1). Only this module knows what paths look like. */
export function pathOf(screen: Screen): string {
  switch (screen.name) {
    case "home":
      return "/";
    case "calculator":
      return `/calculators/${encodeURIComponent(screen.id)}`;
  }
}

/** The screen at a path. An unknown path shows home. */
export function screenAt(path: string): Screen {
  const encoded = /^\/calculators\/([^/]+)$/.exec(path)?.[1];
  if (encoded === undefined) return HOME;
  try {
    return { name: "calculator", id: decodeURIComponent(encoded) };
  } catch {
    // Not valid percent-encoding.
    return HOME;
  }
}
