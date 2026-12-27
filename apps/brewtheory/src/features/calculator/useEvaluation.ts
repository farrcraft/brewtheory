import { useEffect, useEffectEvent, useRef } from "react";
import { useCommands, useLatestAnswer, type CalculatorForm, type Evaluation, type LatestAnswer } from "../../commands";
import { useCalculatorForm } from "../../session";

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
  const [form, setForm] = useCalculatorForm(calculator);
  const [answer, ask] = useLatestAnswer<Evaluation>();
  // A command that was started earlier may end after the form has changed again.
  const latest = useRef(form);

  const evaluate = () => {
    const asked = latest.current;
    ask(() => calculators.evaluateCalculator(calculator, asked));
  };
  const change = (next: CalculatorForm) => {
    latest.current = next;
    setForm(next);
    evaluate();
  };
  const evaluateOnOpening = useEffectEvent(evaluate);
  useEffect(() => {
    evaluateOnOpening();
  }, []);

  return { form, answer, change, evaluate };
}
