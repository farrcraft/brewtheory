import type { ErrorDto, ParamDto, QuantityDto } from "../bindings/commands";
import type { CommandResult } from "./result";

/** What a command answered: exactly one of `ok` and `error`. */
export interface Answer<T> {
  ok?: T;
  error?: ErrorDto;
}

/** What the mock's features share, as the features in Rust share the session. */
export interface MockSession {
  /** The decimal separator of the device's locale. */
  decimalSeparator: string;
  /** The unit preferences in effect, or `null` until they are loaded. */
  preferences: PreferencesDocument | null;
  /** What is saved of each calculator, by calculator id, or `null` until it is loaded. */
  calculators: Record<string, SavedCalculator> | null;
}

/** What the app stores of one calculator. */
export interface SavedCalculator {
  inputs: Record<string, QuantityDto | null>;
  /** The brewer's default models, by result id. */
  models: Record<string, string>;
}

/** The unit preferences, as the app stores them. */
export interface PreferencesDocument {
  version: number;
  system: string;
  overrides: Record<string, string>;
}

/** Whether two documents hold the same preferences. */
export function sameDocument(a: PreferencesDocument | null, b: PreferencesDocument | null): boolean {
  const key = (d: PreferencesDocument | null) =>
    d && JSON.stringify([d.version, d.system, Object.entries(d.overrides).sort()]);
  return key(a) === key(b);
}

/**
 * A recorded answer of a command, for these arguments in a locale with this decimal separator. `just fixtures` generates
 * every fixture from the real code, and the app crate's `mock_fixtures` tests fail when one is stale, so these never drift
 * from Rust and the mock never computes anything.
 */
export interface Fixture<Args, T> extends Answer<T> {
  name: string;
  decimalSeparator: string;
  args: Args;
}

/** The error code the mock returns for arguments it has no fixture for. */
export const NO_FIXTURE_CODE = "mock.no_fixture";

/** A fixture's answer, or a `mock.no_fixture` error that names the arguments. */
export function answer<T>(fixture: Answer<T> | undefined, args: Record<string, ParamDto>): Promise<CommandResult<T>> {
  if (fixture?.ok !== undefined) return Promise.resolve({ status: "ok", data: structuredClone(fixture.ok) });
  const error = fixture?.error ?? { code: NO_FIXTURE_CODE, params: args };
  return Promise.resolve({ status: "error", error: structuredClone(error) });
}
