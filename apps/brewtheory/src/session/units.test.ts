import { describe, expect, it } from "vitest";
import type { CalculatorForm, Evaluation, Preferences } from "../commands";
import { mockFixtures } from "../commands/mock";
import { afterPreferenceChange, withFieldUnit } from "./units";

function raise(problem: string): never {
  throw new Error(problem);
}

const calculator = mockFixtures.calculators.listCalculators[0]?.ok?.[0]?.calculators[0] ?? raise("no calculator");
const { loadPreferences } = mockFixtures.preferences;
const preferencesOf = (name: string): Preferences =>
  loadPreferences.find((fixture) => fixture.name === name)?.ok ?? raise(name);
const US = preferencesOf("stored system");
const US_PLATO = preferencesOf("stored system and override");
const METRIC = preferencesOf("stored metric");

/** The core's answer to a form of Reference A in the US. */
const evaluated = (name: string) => {
  const fixture = mockFixtures.calculators.evaluateCalculator.find((each) => each.name === `US: ${name}`);
  if (fixture?.ok === undefined) throw new Error(`no fixture ${name}`);
  return { form: fixture.args.form, evaluation: fixture.ok };
};
const fieldIn = (evaluation: Evaluation, id: string) => {
  const field = evaluation.inputs.find((input) => input.id === id);
  if (field === undefined) throw new Error(`no field ${id}`);
  return field;
};
const HELD = { entry: { held: { value: 1.05, unit: "sg" } } };

describe("withFieldUnit", () => {
  const { form, evaluation } = evaluated('reference_a, gravity "1.050"');

  it("holds a valid number as it was entered", () => {
    const next = withFieldUnit(form, fieldIn(evaluation, "gravity"), "plato");
    expect(next.inputs.gravity).toEqual({ ...HELD, unit: "plato" });
  });

  it("keeps a text that has no valid value, to be read in the new unit", () => {
    const invalid = evaluated('gravity "12"');
    const next = withFieldUnit(invalid.form, fieldIn(invalid.evaluation, "gravity"), "plato");
    expect(next.inputs.gravity).toEqual({ entry: { typed: "12" }, unit: "plato" });
  });

  it("changes nothing if the answer is about an earlier text", () => {
    const newer: CalculatorForm = { ...form, inputs: { gravity: { entry: { typed: "1.0501" } } } };
    expect(withFieldUnit(newer, fieldIn(evaluation, "gravity"), "plato")).toBe(newer);
  });
});

describe("afterPreferenceChange", () => {
  const answered = evaluated('reference_a, gravity "1.050"');
  const change = (form: CalculatorForm, after: Preferences, about: typeof answered | null = answered) =>
    afterPreferenceChange(form, calculator, about, US, after);

  it("holds what was typed in a unit that is no longer the preferred one", () => {
    expect(change(answered.form, US_PLATO)).toEqual({ inputs: { gravity: HELD }, outputs: {} });
  });

  it("leaves other kinds as they are", () => {
    // Gravity is in SG in both systems.
    expect(change(answered.form, METRIC)).toEqual(answered.form);
  });

  it("keeps the old unit of a text that hasn't been read yet, so that its number keeps its meaning", () => {
    const form: CalculatorForm = { inputs: { gravity: { entry: { typed: "1.0501" } } }, outputs: {} };
    const pinned = { gravity: { entry: { typed: "1.0501" }, unit: "sg" } };
    expect(change(form, US_PLATO).inputs).toEqual(pinned);
    expect(change(form, US_PLATO, null).inputs).toEqual(pinned);
  });

  it("ends one-off switches of the kinds that change, and keeps models and other switches", () => {
    const form: CalculatorForm = {
      inputs: {
        gravity: { ...HELD, unit: "plato" },
        volume: { entry: { held: { value: 5, unit: "gal" } }, unit: "l" },
      },
      outputs: { temperature: { unit: "C", model: "gentle" } },
    };
    expect(change(form, METRIC)).toEqual({
      inputs: { gravity: { ...HELD, unit: "plato" }, volume: { entry: { held: { value: 5, unit: "gal" } } } },
      outputs: { temperature: { model: "gentle" } },
    });
    const onlyUnit = { ...form, outputs: { temperature: { unit: "C" } } };
    expect(change(onlyUnit, METRIC).outputs).toEqual({});
  });
});
