import type { ErrorDto, ParamDto } from "../bindings/commands";
import type { CommandResult } from "./result";

/**
 * A recorded answer of a command: exactly one of `ok` and `error`, for these arguments in a locale with this decimal
 * separator. The app crate's `mock_fixtures` tests run every fixture through the real code, so these never drift
 * from Rust and the mock never computes anything.
 */
export interface Fixture<Args, T> {
  name: string;
  decimalSeparator: string;
  args: Args;
  ok?: T;
  error?: ErrorDto;
}

/** The error code the mock returns for arguments it has no fixture for. */
export const NO_FIXTURE_CODE = "mock.no_fixture";

/** A fixture's answer, or a `mock.no_fixture` error that names the arguments. */
export function answer<T>(
  fixture: Fixture<unknown, T> | undefined,
  args: Record<string, ParamDto>,
): Promise<CommandResult<T>> {
  if (fixture?.ok !== undefined) return Promise.resolve({ status: "ok", data: structuredClone(fixture.ok) });
  const error = fixture?.error ?? { code: NO_FIXTURE_CODE, params: args };
  return Promise.resolve({ status: "error", error: structuredClone(error) });
}
