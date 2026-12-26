import { useEffect, useEffectEvent } from "react";
import {
  lastAnswer,
  useCommands,
  useLatestAnswer,
  type Calculator,
  type CalculatorForm,
  type Evaluation,
} from "../../commands";
import { Message, NumberField } from "../../components";
import { commandErrorText } from "../../messages";
import { ScreenHeader } from "../../navigation";
import { useCalculatorForm } from "../../session";
import { Announcement } from "./Announcement";
import styles from "./CalculatorScreen.module.css";
import { Plate } from "./Plate";
import { ResultMessages } from "./ResultMessages";
import { SecondaryResult } from "./SecondaryResult";
import { shownResults, spokenResults } from "./shown";

/** The form after the brewer has typed `text` in a field. */
function withTyped(form: CalculatorForm, input: string, text: string): CalculatorForm {
  return { ...form, inputs: { ...form.inputs, [input]: { ...form.inputs[input], entry: { typed: text } } } };
}

/** A calculator's results and inputs. The results follow every change of an input (SPEC-0002 R-7, R-9). */
export function CalculatorScreen({ calculator }: { calculator: Calculator }) {
  const { calculators } = useCommands();
  const [form, setForm] = useCalculatorForm(calculator.id);
  const [answer, ask] = useLatestAnswer<Evaluation>();

  const evaluate = (next: CalculatorForm) => {
    ask(() => calculators.evaluateCalculator(calculator.id, next));
  };
  const evaluateOnOpening = useEffectEvent(() => {
    evaluate(form);
  });
  useEffect(() => {
    evaluateOnOpening();
  }, []);

  const last = lastAnswer(answer);
  const [primary, ...secondary] = shownResults(answer, last, calculator);
  return (
    <>
      <ScreenHeader title={calculator.name} back="Home" />
      {answer.status !== "loading" && primary !== undefined && (
        <div className={styles.screen}>
          <div className={styles.results}>
            <Plate result={primary} />
            <ResultMessages shown={primary.shown} />
            {answer.status === "failed" && <Message kind="error">{commandErrorText(answer.error)}</Message>}
            {secondary.map((result) => (
              <SecondaryResult key={result.id} result={result} />
            ))}
          </div>
          <div className={styles.inputs}>
            {calculator.inputs.map(({ id, label, help }) => {
              const field = last?.inputs.find((input) => input.id === id);
              return (
                // Only the core knows a field's unit, so there is no field before its first answer.
                field !== undefined && (
                  <NumberField
                    key={id}
                    label={label}
                    help={help}
                    // The brewer's own text, while they type (ADR-0011 Decision 6).
                    text={form.inputs[id]?.entry.typed ?? field.text}
                    onChange={(text) => {
                      const next = withTyped(form, id, text);
                      setForm(next);
                      evaluate(next);
                    }}
                    unit={field.unit.label}
                    allowsNegative={field.allowsNegative}
                    error={answer.status === "answered" ? field.error : null}
                  />
                )
              );
            })}
          </div>
          <Announcement text={spokenResults([primary, ...secondary])} />
        </div>
      )}
    </>
  );
}
