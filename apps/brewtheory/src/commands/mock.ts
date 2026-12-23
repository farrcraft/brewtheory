import type { AppInfo, CommandClient } from "./client";
import { createMockUnits, unitsFixtures } from "./units/mock";

/** Fixture data the mock commands return. Tests import these to assert against. */
export const mockFixtures = {
  appInfo: { name: "BrewTheory", version: "0.0.0-mock" } satisfies AppInfo,
  units: unitsFixtures,
};

/**
 * Serves fixtures instead of calling Rust, for the browser dev loop and for tests. It answers as a device whose locale
 * uses `decimalSeparator`.
 */
export function createMockClient(fixtures: typeof mockFixtures = mockFixtures, decimalSeparator = "."): CommandClient {
  return {
    kind: "mock",
    appInfo: () => Promise.resolve({ ...fixtures.appInfo }),
    units: createMockUnits(fixtures.units, decimalSeparator),
  };
}
