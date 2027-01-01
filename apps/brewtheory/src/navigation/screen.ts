/** The app's screens. A new one is added here, with its path below. */
export type Screen = { name: "home" } | { name: "calculator"; id: string } | { name: "units" } | { name: "about" };

const HOME: Screen = { name: "home" };
const UNITS_PATH = "/units";
const ABOUT_PATH = "/about";

/** The path of a screen (ADR-0011 Decision 1). Only this module knows what paths look like. */
export function pathOf(screen: Screen): string {
  switch (screen.name) {
    case "home":
      return "/";
    case "calculator":
      return `/calculators/${encodeURIComponent(screen.id)}`;
    case "units":
      return UNITS_PATH;
    case "about":
      return ABOUT_PATH;
  }
}

/** The screen at a path. An unknown path shows home. */
export function screenAt(path: string): Screen {
  if (path === UNITS_PATH) return { name: "units" };
  if (path === ABOUT_PATH) return { name: "about" };
  const encoded = /^\/calculators\/([^/]+)$/.exec(path)?.[1];
  if (encoded === undefined) return HOME;
  try {
    return { name: "calculator", id: decodeURIComponent(encoded) };
  } catch {
    // Not valid percent-encoding.
    return HOME;
  }
}
