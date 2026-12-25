import type { ErrorDto, ParamDto } from "../bindings/commands";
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
