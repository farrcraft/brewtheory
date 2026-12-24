import type { ParamDto } from "../../bindings/commands";
import { answer, type Answer, type MockSession } from "../fixture";
import type { CommandResult } from "../result";
import type { Locale, Preferences, PreferencesClient } from "./client";
import clearUnitOverrideJson from "./fixtures/clear-unit-override.json";
import loadPreferencesJson from "./fixtures/load-preferences.json";
import resetUnitOverridesJson from "./fixtures/reset-unit-overrides.json";
import setUnitOverrideJson from "./fixtures/set-unit-override.json";
import setUnitSystemJson from "./fixtures/set-unit-system.json";

/** The document the app stores. */
export interface PreferencesDocument {
  version: number;
  system: string;
  overrides: Record<string, string>;
}

/**
 * A recorded answer of a preferences command, for these arguments and the document `before` the call: the stored one
 * for `load_preferences` (`null` on a first launch), or else the one in effect. `after` is the document in effect once
 * the call has succeeded.
 */
export interface PreferencesFixture<Args> extends Answer<Preferences> {
  name: string;
  before: PreferencesDocument | null;
  args: Args;
  after?: PreferencesDocument;
}

/** The recorded answers of the preferences commands. */
export const preferencesFixtures = {
  // The JSON's inferred types are unions of every fixture's shape; the Rust tests check the shapes.
  loadPreferences: loadPreferencesJson as PreferencesFixture<{ locale: Locale }>[],
  setUnitSystem: setUnitSystemJson as PreferencesFixture<{ system: string }>[],
  setUnitOverride: setUnitOverrideJson as PreferencesFixture<{ kind: string; unit: string }>[],
  clearUnitOverride: clearUnitOverrideJson as PreferencesFixture<{ kind: string }>[],
  resetUnitOverrides: resetUnitOverridesJson as PreferencesFixture<Record<string, never>>[],
};

/** Where the mock keeps the stored document, so that reloading the page behaves like restarting the app. */
export const MOCK_STORAGE_KEY = "brewtheory.mock.preferences";

function sameDocument(a: PreferencesDocument | null, b: PreferencesDocument | null): boolean {
  const key = (d: PreferencesDocument | null) =>
    d && JSON.stringify([d.version, d.system, Object.entries(d.overrides).sort()]);
  return key(a) === key(b);
}

/**
 * Serves the preferences fixtures. It holds the document in effect and looks up what each call does to it, but never
 * resolves a unit itself. Loading also sets the `session`'s locale.
 */
export function createMockPreferences(
  fixtures: typeof preferencesFixtures,
  session: MockSession,
  storage: Storage = window.localStorage,
): PreferencesClient {
  let current: PreferencesDocument | null = null;

  function change<Args>(
    recorded: PreferencesFixture<Args>[],
    matches: (args: Args) => boolean,
    args: Record<string, ParamDto>,
  ): Promise<CommandResult<Preferences>> {
    const fixture = recorded.find((f) => matches(f.args) && sameDocument(f.before, current));
    if (fixture?.after !== undefined) {
      current = fixture.after;
      storage.setItem(MOCK_STORAGE_KEY, JSON.stringify(current));
    }
    return answer(fixture, args);
  }

  return {
    loadPreferences: (locale) => {
      session.decimalSeparator = locale.decimalSeparator;
      const json = storage.getItem(MOCK_STORAGE_KEY);
      const stored = json === null ? null : (JSON.parse(json) as PreferencesDocument);
      const fixture = fixtures.loadPreferences.find(
        ({ args, before }) =>
          args.locale.decimalSeparator === locale.decimalSeparator &&
          args.locale.language === locale.language &&
          sameDocument(before, stored),
      );
      current = fixture?.after ?? null;
      return answer(fixture, { ...locale });
    },
    setUnitSystem: (system) => change(fixtures.setUnitSystem, (args) => args.system === system, { system }),
    setUnitOverride: (kind, unit) =>
      change(fixtures.setUnitOverride, (args) => args.kind === kind && args.unit === unit, { kind, unit }),
    clearUnitOverride: (kind) => change(fixtures.clearUnitOverride, (args) => args.kind === kind, { kind }),
    resetUnitOverrides: () => change(fixtures.resetUnitOverrides, () => true, {}),
  };
}
