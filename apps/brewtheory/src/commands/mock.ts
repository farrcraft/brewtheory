import type {
  AppInfo,
  CommandClient,
  CommandResult,
  ErrorDto,
  GravityResult,
  GravityUnitDto,
  QuantityDto,
} from "./client";
import convertGravityJson from "./fixtures/convert-gravity.json";

/**
 * A recorded answer of `convert_gravity`. The app crate's `mock_fixtures` test runs every fixture through the
 * real command, so these never drift from Rust and the mock never computes anything.
 */
export interface ConvertGravityFixture {
  name: string;
  input: QuantityDto;
  to: GravityUnitDto;
  ok?: GravityResult;
  error?: ErrorDto;
}

/** The error code the mock returns for arguments it has no fixture for. */
export const NO_FIXTURE_CODE = "mock.no_fixture";

/** Fixture data the mock commands return. Tests import these to assert against. */
export const mockFixtures = {
  appInfo: { name: "BrewTheory", version: "0.0.0-mock" } satisfies AppInfo,
  // The JSON's inferred types are wider (plain strings); the Rust test checks its shape.
  convertGravity: convertGravityJson as ConvertGravityFixture[],
};

/** The fixture with exactly these arguments, if there is one. */
export function findConvertGravityFixture(
  fixtures: readonly ConvertGravityFixture[],
  input: QuantityDto,
  to: GravityUnitDto,
): ConvertGravityFixture | undefined {
  return fixtures.find(
    (fixture) => fixture.input.value === input.value && fixture.input.unit === input.unit && fixture.to === to,
  );
}

function answer(fixture: ConvertGravityFixture | undefined, input: QuantityDto, to: GravityUnitDto) {
  const result: CommandResult<GravityResult> =
    fixture?.ok !== undefined
      ? { status: "ok", data: structuredClone(fixture.ok) }
      : fixture?.error !== undefined
        ? { status: "error", error: structuredClone(fixture.error) }
        : {
            status: "error",
            error: { code: NO_FIXTURE_CODE, params: { value: input.value, unit: input.unit, to } },
          };
  return Promise.resolve(result);
}

/** Serves fixtures instead of calling Rust, for the browser dev loop and for tests. */
export function createMockClient(fixtures: typeof mockFixtures = mockFixtures): CommandClient {
  return {
    kind: "mock",
    appInfo: () => Promise.resolve({ ...fixtures.appInfo }),
    convertGravity: (input, to) => answer(findConvertGravityFixture(fixtures.convertGravity, input, to), input, to),
  };
}
