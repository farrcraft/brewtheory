import { calculatorsFixtures, createMockCalculators } from "./calculators/mock";
import type { AppInfo, CommandClient } from "./client";
import type { MockSession } from "./fixture";
import { createMockPreferences, preferencesFixtures } from "./preferences/mock";
import { createMockUnits, unitsFixtures } from "./units/mock";

/** Fixture data the mock commands return. Tests import these to assert against. */
export const mockFixtures = {
  appInfo: { name: "BrewTheory", version: "0.0.0-mock" } satisfies AppInfo,
  calculators: calculatorsFixtures,
  preferences: preferencesFixtures,
  units: unitsFixtures,
};

/**
 * Serves fixtures instead of calling Rust, for the browser dev loop and for tests. Numbers use "." until
 * `loadPreferences` sets the locale, as in the app.
 */
export function createMockClient(fixtures: typeof mockFixtures = mockFixtures): CommandClient {
  const session: MockSession = { decimalSeparator: ".", preferences: null, calculators: null };
  return {
    kind: "mock",
    appInfo: () => Promise.resolve({ ...fixtures.appInfo }),
    calculators: createMockCalculators(fixtures.calculators, session),
    preferences: createMockPreferences(fixtures.preferences, session),
    units: createMockUnits(fixtures.units, session),
  };
}
