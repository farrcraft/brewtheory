import {
  answer,
  sameDocument,
  type Answer,
  type Fixture,
  type MockSession,
  type PreferencesDocument,
} from "../fixture";
import type { CalculatorForm, CalculatorGroup, CalculatorsClient, Evaluation } from "./client";
import evaluateCalculatorJson from "./fixtures/evaluate-calculator.json";
import listCalculatorsJson from "./fixtures/list-calculators.json";

/** A recorded answer for this form, with these preferences in effect. */
export interface EvaluationFixture extends Fixture<{ calculator: string; form: CalculatorForm }, Evaluation> {
  preferences: PreferencesDocument;
}

/** The recorded answers of the calculators commands. */
export const calculatorsFixtures = {
  // The JSON's inferred types are unions of every fixture's shape; the Rust tests check the shapes.
  listCalculators: listCalculatorsJson as (Answer<CalculatorGroup[]> & { name: string })[],
  evaluateCalculator: evaluateCalculatorJson as unknown as EvaluationFixture[],
};

/** A form as text, the same for every order of its keys, and whether a choice is `null` or left out. */
function formKey(form: CalculatorForm): string {
  return JSON.stringify(form, (_key, value: unknown) =>
    typeof value === "object" && value !== null
      ? Object.fromEntries(
          Object.entries(value)
            .filter(([, member]) => member !== null)
            .sort(([a], [b]) => (a < b ? -1 : 1)),
        )
      : value,
  );
}

/** Serves the calculators fixtures recorded for the `session`'s locale and preferences. */
export function createMockCalculators(
  fixtures: typeof calculatorsFixtures,
  session: Readonly<MockSession>,
): CalculatorsClient {
  return {
    listCalculators: () => answer(fixtures.listCalculators[0], {}),
    evaluateCalculator: (calculator, form) => {
      const key = formKey(form);
      const fixture = fixtures.evaluateCalculator.find(
        (f) =>
          f.decimalSeparator === session.decimalSeparator &&
          sameDocument(f.preferences, session.preferences) &&
          f.args.calculator === calculator &&
          formKey(f.args.form) === key,
      );
      return answer(fixture, { calculator, form: key });
    },
  };
}
