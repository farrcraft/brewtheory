import type { QuantityDto } from "../../bindings/commands";
import { answer, type Fixture, type MockSession } from "../fixture";
import type { ConversionInfo, ConvertedQuantity, ParsedQuantity, UnitsClient } from "./client";
import conversionInfoJson from "./fixtures/conversion-info.json";
import convertQuantityJson from "./fixtures/convert-quantity.json";
import parseQuantityJson from "./fixtures/parse-quantity.json";

/** The recorded answers of the units commands. */
export const unitsFixtures = {
  // The JSON's inferred types are unions of every fixture's shape; the Rust tests check the shapes.
  parseQuantity: parseQuantityJson as Fixture<{ text: string; kind: string; unit: string }, ParsedQuantity>[],
  convertQuantity: convertQuantityJson as Fixture<
    { value: QuantityDto; kind: string; to: string },
    ConvertedQuantity
  >[],
  conversionInfo: conversionInfoJson as Fixture<{ kind: string; from: string; to: string }, ConversionInfo | null>[],
};

/** Serves the units fixtures recorded for the `session`'s locale. */
export function createMockUnits(
  fixtures: typeof unitsFixtures,
  session: Readonly<Pick<MockSession, "decimalSeparator">>,
): UnitsClient {
  const inLocale = (fixture: { decimalSeparator: string }) => fixture.decimalSeparator === session.decimalSeparator;
  return {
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
