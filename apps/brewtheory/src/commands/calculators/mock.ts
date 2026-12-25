import {
  answer,
  sameDocument,
  type Answer,
  type Fixture,
  type MockSession,
  type PreferencesDocument,
  type SavedCalculator,
} from "../fixture";
import type { CommandResult } from "../result";
import type { CalculatorForm, CalculatorGroup, CalculatorsClient, Evaluation } from "./client";
import evaluateCalculatorJson from "./fixtures/evaluate-calculator.json";
import listCalculatorsJson from "./fixtures/list-calculators.json";

/** A recorded answer for this form, with these preferences and default models in effect. */
export interface EvaluationFixture extends Fixture<{ calculator: string; form: CalculatorForm }, Evaluation> {
  preferences: PreferencesDocument;
  /** The default models of the calculator, by result id. Left out if there are none. */
  defaultModels?: Record<string, string>;
}

/** The recorded answers of the calculators commands. */
export const calculatorsFixtures = {
  // The JSON's inferred types are unions of every fixture's shape; the Rust tests check the shapes.
  listCalculators: listCalculatorsJson as (Answer<CalculatorGroup[]> & { name: string })[],
  evaluateCalculator: evaluateCalculatorJson as unknown as EvaluationFixture[],
};

/** Where the mock keeps the calculators' state, so that reloading the page behaves like restarting the app. */
export const MOCK_CALCULATORS_KEY = "brewtheory.mock.calculators";

/** An object as text, the same for every order of its keys, and whether a member is `null` or left out. */
function objectKey(object: object): string {
  return JSON.stringify(object, (_key, value: unknown) =>
    typeof value === "object" && value !== null
      ? Object.fromEntries(
          Object.entries(value)
            .filter(([, member]) => member !== null)
            .sort(([a], [b]) => (a < b ? -1 : 1)),
        )
      : value,
  );
}

/** The stored state, or none if it can't be read. */
function readStored(storage: Storage): Record<string, SavedCalculator> {
  try {
    return JSON.parse(storage.getItem(MOCK_CALCULATORS_KEY) ?? "{}") as Record<string, SavedCalculator>;
  } catch {
    return {};
  }
}

/**
 * Serves the calculators fixtures recorded for the `session`'s locale, preferences, and default models. It keeps what is
 * saved and returns it as it is, without the checks that the app makes.
 */
export function createMockCalculators(
  fixtures: typeof calculatorsFixtures,
  session: MockSession,
  storage: Storage = window.localStorage,
): CalculatorsClient {
  /** Changes what is saved of a calculator. As in the app, that needs the state to be loaded. */
  function change(calculator: string, edit: (saved: SavedCalculator) => SavedCalculator): Promise<CommandResult<null>> {
    if (session.calculators === null) return answer<null>(undefined, { calculator });
    const saved = session.calculators[calculator] ?? { inputs: {}, models: {} };
    session.calculators = { ...session.calculators, [calculator]: edit(saved) };
    storage.setItem(MOCK_CALCULATORS_KEY, JSON.stringify(session.calculators));
    return answer<null>({ ok: null }, {});
  }

  return {
    listCalculators: () => answer(fixtures.listCalculators[0], {}),
    evaluateCalculator: (calculator, form) => {
      const key = objectKey(form);
      const { calculators } = session;
      const models = objectKey(calculators?.[calculator]?.models ?? {});
      const fixture = fixtures.evaluateCalculator.find(
        (f) =>
          calculators !== null &&
          f.decimalSeparator === session.decimalSeparator &&
          sameDocument(f.preferences, session.preferences) &&
          f.args.calculator === calculator &&
          objectKey(f.defaultModels ?? {}) === models &&
          objectKey(f.args.form) === key,
      );
      return answer(fixture, { calculator, form: key });
    },
    loadCalculators: () => {
      session.calculators = readStored(storage);
      const inputs = Object.entries(session.calculators).map(([id, saved]) => [id, saved.inputs] as const);
      return answer({ ok: Object.fromEntries(inputs) }, {});
    },
    saveCalculatorInputs: (calculator, inputs) => change(calculator, (saved) => ({ ...saved, inputs })),
    setDefaultModel: (calculator, output, model) =>
      change(calculator, (saved) => ({ ...saved, models: { ...saved.models, [output]: model } })),
    resetDefaultModel: (calculator, output) =>
      change(calculator, (saved) => ({
        ...saved,
        models: Object.fromEntries(Object.entries(saved.models).filter(([id]) => id !== output)),
      })),
  };
}
