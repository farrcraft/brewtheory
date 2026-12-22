import type {
  AppInfo,
  CommandClient,
  CommandResult,
  ConversionInfo,
  ConvertedQuantity,
  ErrorDto,
  ParamDto,
  ParsedQuantity,
  QuantityDto,
} from "./client";
import conversionInfoJson from "./fixtures/conversion-info.json";
import convertQuantityJson from "./fixtures/convert-quantity.json";
import parseQuantityJson from "./fixtures/parse-quantity.json";

/**
 * A recorded answer of a command: exactly one of `ok` and `error`, for these arguments in a locale with this decimal
 * separator. The app crate's `mock_fixtures` tests run every fixture through the real session, so these never drift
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

/** Fixture data the mock commands return. Tests import these to assert against. */
export const mockFixtures = {
  appInfo: { name: "BrewTheory", version: "0.0.0-mock" } satisfies AppInfo,
  // The JSON's inferred types are unions of every fixture's shape; the Rust tests check the shapes.
  parseQuantity: parseQuantityJson as Fixture<{ text: string; kind: string; unit: string }, ParsedQuantity>[],
  convertQuantity: convertQuantityJson as Fixture<
    { value: QuantityDto; kind: string; to: string },
    ConvertedQuantity
  >[],
  conversionInfo: conversionInfoJson as Fixture<{ kind: string; from: string; to: string }, ConversionInfo | null>[],
};

function answer<T>(
  fixture: Fixture<unknown, T> | undefined,
  args: Record<string, ParamDto>,
): Promise<CommandResult<T>> {
  if (fixture?.ok !== undefined) return Promise.resolve({ status: "ok", data: structuredClone(fixture.ok) });
  const error = fixture?.error ?? { code: NO_FIXTURE_CODE, params: args };
  return Promise.resolve({ status: "error", error: structuredClone(error) });
}

/**
 * Serves fixtures instead of calling Rust, for the browser dev loop and for tests. It answers as a device whose locale
 * uses `decimalSeparator`.
 */
export function createMockClient(fixtures: typeof mockFixtures = mockFixtures, decimalSeparator = "."): CommandClient {
  const inLocale = (fixture: { decimalSeparator: string }) => fixture.decimalSeparator === decimalSeparator;
  return {
    kind: "mock",
    appInfo: () => Promise.resolve({ ...fixtures.appInfo }),
    parseQuantity: (text, kind, unit) =>
      answer(
        fixtures.parseQuantity.find(
          (f) => inLocale(f) && f.args.text === text && f.args.kind === kind && f.args.unit === unit,
        ),
        { text, kind, unit },
      ),
    convertQuantity: (value, kind, to) =>
      answer(
        fixtures.convertQuantity.find(
          (f) =>
            inLocale(f) &&
            f.args.value.value === value.value &&
            f.args.value.unit === value.unit &&
            f.args.kind === kind &&
            f.args.to === to,
        ),
        { value: value.value, unit: value.unit, kind, to },
      ),
    conversionInfo: (kind, from, to) =>
      answer(
        fixtures.conversionInfo.find(
          (f) => inLocale(f) && f.args.kind === kind && f.args.from === from && f.args.to === to,
        ),
        { kind, from, to },
      ),
  };
}
