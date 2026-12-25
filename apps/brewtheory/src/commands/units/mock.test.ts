import { describe, expect, it } from "vitest";
import { NO_FIXTURE_CODE, type Fixture, type MockSession } from "../fixture";
import { createMockUnits, unitsFixtures } from "./mock";

/** What the client must answer for a fixture. */
const expected = <T>({ ok, error }: Fixture<unknown, T>) =>
  error === undefined ? { status: "ok", data: ok } : { status: "error", error };

const clientFor = (session: Pick<MockSession, "decimalSeparator">) => createMockUnits(unitsFixtures, session);

describe("createMockUnits", () => {
  it.each(unitsFixtures.parseQuantity)("answers parseQuantity from its fixture: $name", async (fixture) => {
    const { text, kind, unit } = fixture.args;
    expect(await clientFor(fixture).parseQuantity(text, kind, unit)).toEqual(expected(fixture));
  });

  it.each(unitsFixtures.convertQuantity)("answers convertQuantity from its fixture: $name", async (fixture) => {
    const { value, kind, to } = fixture.args;
    expect(await clientFor(fixture).convertQuantity(value, kind, to)).toEqual(expected(fixture));
  });

  it.each(unitsFixtures.conversionInfo)("answers conversionInfo from its fixture: $name", async (fixture) => {
    const { kind, from, to } = fixture.args;
    expect(await clientFor(fixture).conversionInfo(kind, from, to)).toEqual(expected(fixture));
  });

  it("answers null for an exact conversion, not a missing fixture", async () => {
    expect(await clientFor({ decimalSeparator: "." }).conversionInfo("volume_large", "l", "gal")).toEqual({
      status: "ok",
      data: null,
    });
  });

  it("answers for the locale it is given", async () => {
    const convert = (decimalSeparator: string) =>
      clientFor({ decimalSeparator }).convertQuantity({ value: 5, unit: "gal" }, "volume_large", "l");
    expect(await convert(".")).toMatchObject({ data: { display: "18.93 L" } });
    expect(await convert(",")).toMatchObject({ data: { display: "18,93 L" } });
  });

  it("reports arguments it has no fixture for, and never computes an answer", async () => {
    const client = clientFor({ decimalSeparator: "." });
    expect(await client.parseQuantity("1.06", "gravity", "sg")).toEqual({
      status: "error",
      error: { code: NO_FIXTURE_CODE, params: { text: "1.06", kind: "gravity", unit: "sg" } },
    });
    expect(await client.convertQuantity({ value: 1.06, unit: "sg" }, "gravity", "plato")).toEqual({
      status: "error",
      error: { code: NO_FIXTURE_CODE, params: { value: 1.06, unit: "sg", kind: "gravity", to: "plato" } },
    });
    expect(await client.conversionInfo("time", "min", "hr")).toMatchObject({ error: { code: NO_FIXTURE_CODE } });
  });
});
