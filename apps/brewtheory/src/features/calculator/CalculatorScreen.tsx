import { lastAnswer, type Calculator, type CalculatorForm } from "../../commands";
import { Message, NumberField } from "../../components";
import { commandErrorText } from "../../messages";
import { ScreenHeader } from "../../navigation";
import { Announcement } from "./Announcement";
import styles from "./CalculatorScreen.module.css";
import { FormulaDetail } from "./FormulaDetail";
import { ModelChoice } from "./ModelChoice";
import { Plate } from "./Plate";
import { ResultMessages } from "./ResultMessages";
import { SecondaryResult } from "./SecondaryResult";
import { shownResults, spokenResults } from "./shown";
import { useEvaluation } from "./useEvaluation";

/** The form after the brewer has typed `text` in a field. */
function withTyped(form: CalculatorForm, input: string, text: string): CalculatorForm {
  return { ...form, inputs: { ...form.inputs, [input]: { ...form.inputs[input], entry: { typed: text } } } };
}

/** The form with another model for a result. It lasts until the app restarts (SPEC-0002 R-15). */
function withModel(form: CalculatorForm, output: string, model: string): CalculatorForm {
  return { ...form, outputs: { ...form.outputs, [output]: { ...form.outputs[output], model } } };
}

/** A calculator's results and inputs. The results follow every change of an input (SPEC-0002 R-7, R-9). */
export function CalculatorScreen({ calculator }: { calculator: Calculator }) {
  const { form, answer, change, evaluate } = useEvaluation(calculator.id);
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
                      change(withTyped(form, id, text));
                    }}
                    unit={field.unit.label}
                    allowsNegative={field.allowsNegative}
                    error={answer.status === "answered" ? field.error : null}
                  />
                )
              );
            })}
          </div>
          {[primary, ...secondary].map((result) => (
            <FormulaDetail key={result.id} result={result} inputs={calculator.inputs}>
              {result.model !== null && (
                <ModelChoice
                  calculator={calculator.id}
                  result={result.id}
                  models={calculator.outputs.find(({ id }) => id === result.id)?.models ?? []}
                  // The brewer's choice shows at once, before the answer to it.
                  chosen={form.outputs[result.id]?.model ?? result.model.id}
                  brewersDefault={result.model.brewersDefault}
                  onChoose={(model) => {
                    change(withModel(form, result.id, model));
                  }}
                  onDefaultChange={evaluate}
                />
              )}
            </FormulaDetail>
          ))}
          <Announcement text={spokenResults([primary, ...secondary])} />
        </div>
      )}
    </>
  );
}
