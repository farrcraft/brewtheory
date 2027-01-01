import { lastAnswer, type Calculator, type CalculatorForm } from "../../commands";
import { Message } from "../../components";
import { commandErrorText, INPUTS_NOT_SAVED_TEXT } from "../../messages";
import { ScreenHeader } from "../../navigation";
import { withFieldUnit } from "../../session";
import { Announcement } from "./Announcement";
import styles from "./CalculatorScreen.module.css";
import { ClearInputs } from "./ClearInputs";
import { FormulaDetail } from "./FormulaDetail";
import { InputField } from "./InputField";
import { ModelChoice } from "./ModelChoice";
import { Plate } from "./Plate";
import { ResultMessages } from "./ResultMessages";
import { SecondaryResult } from "./SecondaryResult";
import { shownResults, spokenResults } from "./shown";
import { inputUnitSheet, resultUnitSheet, UnitSheet } from "./UnitSheet";
import { useEvaluation } from "./useEvaluation";

/** The form with another model for a result. It lasts until the app restarts (SPEC-0002 R-15). */
function withModel(form: CalculatorForm, output: string, model: string): CalculatorForm {
  return { ...form, outputs: { ...form.outputs, [output]: { ...form.outputs[output], model } } };
}

/** The form with another unit for a result. It lasts as long as a model does. */
function withResultUnit(form: CalculatorForm, output: string, unit: string): CalculatorForm {
  return { ...form, outputs: { ...form.outputs, [output]: { ...form.outputs[output], unit } } };
}

/** A calculator's results and inputs. The results follow every change of an input (SPEC-0002 R-7, R-9). */
export function CalculatorScreen({ calculator }: { calculator: Calculator }) {
  const { form, answer, change, clear, undoClear, saveFailed, evaluate } = useEvaluation(calculator.id);
  const last = lastAnswer(answer);
  const [primary, ...secondary] = shownResults(answer, last, calculator);
  // Only the core knows a field's unit, so there is no field before its first answer.
  const fields = calculator.inputs.flatMap((input) => {
    const field = last?.inputs.find(({ id }) => id === input.id);
    return field === undefined ? [] : [{ input, field }];
  });
  return (
    <>
      <ScreenHeader title={calculator.name} back="Home" opens={["units"]} />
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
            {fields.map(({ input, field }) => (
              <InputField
                key={input.id}
                input={input}
                field={field}
                isCurrent={answer.status === "answered"}
                form={form}
                onChange={change}
              />
            ))}
            {saveFailed && <Message kind="error">{INPUTS_NOT_SAVED_TEXT}</Message>}
            <ClearInputs onClear={clear} onUndo={undoClear} />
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
          {fields.map(({ input: { id, label, kind, units }, field }) => (
            <UnitSheet
              key={id}
              name={inputUnitSheet(id)}
              label={label}
              kind={kind}
              units={units}
              // The brewer's choice shows at once, as with a model.
              chosen={form.inputs[id]?.unit ?? field.unit.unit}
              reading={field.quantity !== null && field.error === null ? `${field.text} ${field.unit.label}` : null}
              onChoose={(unit) => {
                change(withFieldUnit(form, field, unit));
              }}
            />
          ))}
          {[primary, ...secondary].map(({ id, label, kind, unit, units, shown }) => (
            <UnitSheet
              key={id}
              name={resultUnitSheet(id)}
              label={label}
              kind={kind}
              units={units}
              chosen={form.outputs[id]?.unit ?? unit?.unit ?? ""}
              reading={shown.kind === "value" ? `${shown.number} ${shown.unit}` : null}
              onChoose={(next) => {
                change(withResultUnit(form, id, next));
              }}
            />
          ))}
          <Announcement text={spokenResults([primary, ...secondary])} />
        </div>
      )}
    </>
  );
}
