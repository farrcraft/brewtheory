import { describe, expect, it } from "vitest";
import { NO_FIXTURE_CODE, type MockSession } from "../fixture";
import { calculatorsFixtures, createMockCalculators } from "./mock";

const US: MockSession = { decimalSeparator: ".", preferences: { version: 1, system: "us", overrides: {} } };

const clientFor = (session: MockSession) => createMockCalculators(calculatorsFixtures, session);

const typed = (gravity: string) => ({ inputs: { gravity: { entry: { typed: gravity } } }, outputs: {} });

describe("createMockCalculators", () => {
  it("lists the reference calculators", async () => {
    expect(await clientFor(US).listCalculators()).toMatchObject({
      data: [{ name: "Development", calculators: [{ id: "reference_a" }, { id: "reference_b" }] }],
    });
  });

  it.each(calculatorsFixtures.evaluateCalculator)("answers from its fixture: $name", async (fixture) => {
    const { calculator, form } = fixture.args;
    expect(await clientFor(fixture).evaluateCalculator(calculator, form)).toEqual(
      fixture.error === undefined ? { status: "ok", data: fixture.ok } : { status: "error", error: fixture.error },
    );
  });

  it("answers each character of a typed value", async () => {
    for (const text of ["1", "1.", "1.0", "1.05", "1.050"]) {
      expect(await clientFor(US).evaluateCalculator("reference_a", typed(text))).toMatchObject({
        data: { inputs: [{}, { text }], outputs: [{ outcome: { state: "value" } }, {}] },
      });
    }
  });

  it("follows the preferences in effect", async () => {
    const units = async (system: string) => {
      const session = { ...US, preferences: { version: 1, system, overrides: {} } };
      const result = await clientFor(session).evaluateCalculator("reference_a", { inputs: {}, outputs: {} });
      if (result.status === "error") throw new Error(result.error.code);
      return result.data.outputs.map(({ unit }) => unit.label);
    };
    expect(await units("us")).toEqual(["°F", "°P"]);
    expect(await units("metric")).toEqual(["°C", "°P"]);
  });

  it("treats a null choice as one left out, in any order", async () => {
    const form = {
      outputs: { temperature: { model: "gentle", unit: null } },
      inputs: { gravity: { unit: null, entry: { typed: "1.050" } } },
    };
    expect(await clientFor(US).evaluateCalculator("reference_a", form)).toMatchObject({
      data: { outputs: [{ model: { id: "gentle" } }, {}] },
    });
  });

  it("reports a form it has no fixture for, and one sent before the preferences are loaded", async () => {
    expect(await clientFor(US).evaluateCalculator("reference_a", typed("1.234"))).toMatchObject({
      error: { code: NO_FIXTURE_CODE, params: { calculator: "reference_a" } },
    });
    const unloaded = clientFor({ ...US, preferences: null });
    expect(await unloaded.evaluateCalculator("reference_a", typed("1.050"))).toMatchObject({
      error: { code: NO_FIXTURE_CODE },
    });
  });
});
