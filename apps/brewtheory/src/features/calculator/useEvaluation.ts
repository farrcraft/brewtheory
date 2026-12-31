import { useEffect, useEffectEvent } from "react";
import { useCommands, useLatestAnswer, type CalculatorForm, type Evaluation, type LatestAnswer } from "../../commands";
import { useCalculatorForm, usePreferences } from "../../session";

interface EvaluatedForm {
  form: CalculatorForm;
  answer: LatestAnswer<Evaluation>;
  /** Replaces the form, and evaluates it. */
  change: (next: CalculatorForm) => void;
  /** Empties the form (SPEC-0002 R-14). */
  clear: () => void;
  /** Brings back what was there before `clear`, or is `null` if there is nothing to bring back. */
  undoClear: (() => void) | null;
  /** Whether the latest inputs couldn't be saved. */
  saveFailed: boolean;
  /** Evaluates the form as it is by now, after something else that the answer depends on has changed. */
  evaluate: () => void;
}

/**
 * A calculator's form, and the core's answer to it, which follows every change (SPEC-0002 R-9). Each answer also says what to
 * save, because only the core can read what was typed.
 */
export function useEvaluation(calculator: string): EvaluatedForm {
  const { calculators } = useCommands();
  const { form, current, setForm, clear, undoClear, saveAnswered, saveFailed } = useCalculatorForm(calculator);
  const { preferences } = usePreferences();
  const [answer, ask] = useLatestAnswer<Evaluation>();

  const evaluate = () => {
    // A command that was started earlier may end after the form has changed again.
    const asked = current();
    ask(async () => {
      const result = await calculators.evaluateCalculator(calculator, asked);
      // Also if the brewer has left the screen meanwhile.
      if (result.status === "ok") saveAnswered(asked, result.data);
      return result;
    });
  };
  /** What changes the form also evaluates it. */
  const evaluateAfter = (edit: () => void) => () => {
    edit();
    evaluate();
  };
  const evaluateNow = useEffectEvent(evaluate);
  // On opening, and whenever the preferred units have changed (SPEC-0001 R-19).
  useEffect(() => {
    evaluateNow();
  }, [preferences]);

  return {
    form,
    answer,
    change: (next) => {
      setForm(next);
      evaluate();
    },
    clear: evaluateAfter(clear),
    undoClear: undoClear && evaluateAfter(undoClear),
    saveFailed,
    evaluate,
  };
}
