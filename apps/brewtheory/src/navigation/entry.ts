/** What we record in each history entry (ADR-0011 Decision 1). */
export interface Entry {
  /** How many of our entries are before this one. At 0, going back would leave the app. */
  depth: number;
  /** The open sheet, if there is one. */
  sheet: string | null;
}

/** The current history entry. One that we didn't write, such as the first, is at depth 0 with no sheet. */
export function currentEntry(): Entry {
  const state: unknown = window.history.state;
  if (typeof state !== "object" || state === null) return { depth: 0, sheet: null };
  return {
    depth: "depth" in state && typeof state.depth === "number" ? state.depth : 0,
    sheet: "sheet" in state && typeof state.sheet === "string" ? state.sheet : null,
  };
}

/** Adds an entry after the current one, at `path` or else at the same one. */
export function pushEntry(sheet: string | null, path?: string): void {
  // eslint-disable-next-line boundary/no-arithmetic -- It counts history entries.
  const entry: Entry = { depth: currentEntry().depth + 1, sheet };
  window.history.pushState(entry, "", path);
}

/** Turns the current entry into the first one, at `path`. */
export function replaceEntry(path: string): void {
  const entry: Entry = { depth: 0, sheet: null };
  window.history.replaceState(entry, "", path);
}
