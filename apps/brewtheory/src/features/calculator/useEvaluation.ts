import { useEffect, useEffectEvent } from "react";
import { useCommands, useLatestAnswer, type CalculatorForm, type Evaluation, type LatestAnswer } from "../../commands";
import { useCalculatorForm, usePreferences } from "../../session";

interface EvaluatedForm {
  form: CalculatorForm;
  answer: LatestAnswer<Evaluation>;
  /** Replaces the form, and evaluates it. */
  change: (next: CalculatorForm) => void;
  /** Evaluates the form as it is by now, after something else that the answer depends on has changed. */
  evaluate: () => void;
}

/** A calculator's form, and the core's answer to it, which follows every change (SPEC-0002 R-9). */
export function useEvaluation(calculator: string): EvaluatedForm {
  const { calculators } = useCommands();
  const { form, current, setForm } = useCalculatorForm(calculator);
  const { preferences } = usePreferences();
  const [answer, ask] = useLatestAnswer<Evaluation>();

  const evaluate = () => {
    // A command that was started earlier may end after the form has changed again.
    const asked = current();
    ask(() => calculators.evaluateCalculator(calculator, asked));
  };
  const change = (next: CalculatorForm) => {
    setForm(next);
    evaluate();
  };
  const evaluateNow = useEffectEvent(evaluate);
  // On opening, and whenever the preferred units have changed (SPEC-0001 R-19).
  useEffect(() => {
    evaluateNow();
  }, [preferences]);

  return { form, answer, change, evaluate };
}
