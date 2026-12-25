import { describe, expect, it } from "vitest";
import { NO_FIXTURE_CODE, type MockSession } from "../fixture";
import { calculatorsFixtures, createMockCalculators, MOCK_CALCULATORS_KEY } from "./mock";

const US: MockSession = {
  decimalSeparator: ".",
  preferences: { version: 1, system: "us", overrides: {} },
  calculators: {},
};

const clientFor = (session: MockSession) => createMockCalculators(calculatorsFixtures, { ...session });

/** A client on the browser's storage, as after a page load. */
async function start() {
  const client = clientFor({ ...US, calculators: null });
  return { client, restored: await client.loadCalculators() };
}

const typed = (gravity: string) => ({ inputs: { gravity: { entry: { typed: gravity } } }, outputs: {} });

describe("createMockCalculators", () => {
  it("lists the reference calculators", async () => {
    expect(await clientFor(US).listCalculators()).toMatchObject({
      data: [{ name: "Development", calculators: [{ id: "reference_a" }, { id: "reference_b" }] }],
    });
  });

  it.each(calculatorsFixtures.evaluateCalculator)("answers from its fixture: $name", async (fixture) => {
    const { calculator, form } = fixture.args;
    const calculators = { [calculator]: { inputs: {}, models: fixture.defaultModels ?? {} } };
    expect(await clientFor({ ...fixture, calculators }).evaluateCalculator(calculator, form)).toEqual(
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

  it("restores what was saved after a restart", async () => {
    const { client, restored } = await start();
    expect(restored).toEqual({ status: "ok", data: {} });
    const inputs = { volume: null, gravity: { value: 1.35, unit: "sg" } };
    expect(await client.saveCalculatorInputs("reference_a", inputs)).toEqual({ status: "ok", data: null });
    expect((await start()).restored).toEqual({ status: "ok", data: { reference_a: inputs } });
  });

  it("uses a default model until it is reset, also after a restart", async () => {
    const model = async ({ client }: Awaited<ReturnType<typeof start>>) => {
      const result = await client.evaluateCalculator("reference_a", typed("1.050"));
      if (result.status === "error") throw new Error(result.error.code);
      return result.data.outputs[0]?.model;
    };
    const first = await start();
    await first.client.saveCalculatorInputs("reference_a", {});
    await first.client.setDefaultModel("reference_a", "temperature", "gentle");
    expect(await model(first)).toMatchObject({ id: "gentle", brewersDefault: "gentle" });
    const second = await start();
    expect(await model(second)).toMatchObject({ id: "gentle", brewersDefault: "gentle" });
    await second.client.resetDefaultModel("reference_a", "temperature");
    expect(await model(await start())).toMatchObject({ id: "steep", brewersDefault: null });
  });

  it("starts afresh when the stored state can't be read", async () => {
    localStorage.setItem(MOCK_CALCULATORS_KEY, "{");
    expect((await start()).restored).toEqual({ status: "ok", data: {} });
  });

  it("changes and evaluates nothing before the state is loaded", async () => {
    const client = clientFor({ ...US, calculators: null });
    const noFixture = { error: { code: NO_FIXTURE_CODE } };
    expect(await client.saveCalculatorInputs("reference_a", {})).toMatchObject(noFixture);
    expect(await client.setDefaultModel("reference_a", "temperature", "gentle")).toMatchObject(noFixture);
    expect(await client.evaluateCalculator("reference_a", typed("1.050"))).toMatchObject(noFixture);
    expect(localStorage.getItem(MOCK_CALCULATORS_KEY)).toBeNull();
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
