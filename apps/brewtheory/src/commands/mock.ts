import type { AppInfo, CommandClient } from "./client";

/** Fixture data the mock commands return. Tests import these to assert against. */
export const mockFixtures = {
  appInfo: { name: "BrewTheory", version: "0.0.0-mock" } satisfies AppInfo,
};

/** Serves fixtures instead of calling Rust, for the browser dev loop and for tests. */
export function createMockClient(fixtures: typeof mockFixtures = mockFixtures): CommandClient {
  return {
    kind: "mock",
    appInfo: () => Promise.resolve({ ...fixtures.appInfo }),
  };
}
