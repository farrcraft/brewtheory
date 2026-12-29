import type { Calculator, CalculatorForm, EvaluatedField, Evaluation, Preferences } from "../commands";

type InputRequest = NonNullable<CalculatorForm["inputs"][string]>;

/** The code of the unit that a quantity kind is shown in. */
export const preferredUnit = (preferences: Preferences | null, kind: string) =>
  preferences?.kinds.find((each) => each.kind === kind)?.unit;

/**
 * What a field holds once it is shown in another unit. A valid number stays the quantity it was entered as, which the core
 * converts (SPEC-0001 R-18). Any other text stays as it is, and is read in the new unit (PLAN-0004, open question 4).
 */
const entryOf = ({ error, quantity, text }: EvaluatedField): InputRequest["entry"] =>
  error === null && quantity !== null ? { held: quantity } : { typed: text };

/** Whether an answered `field` is about what the form has in it now. */
const answers = (field: EvaluatedField, request: InputRequest | undefined) =>
  request?.entry.typed === undefined ||
  (request.entry.typed === field.text && (request.unit ?? field.unit.unit) === field.unit.unit);

/**
 * The form with another unit for a field, for the current calculation only (SPEC-0001 R-18). `field` is the field's last
 * answer. If that is about an earlier text, the form stays as it is, because the text would be read in the wrong unit.
 */
export function withFieldUnit(form: CalculatorForm, field: EvaluatedField, unit: string): CalculatorForm {
  if (!answers(field, form.inputs[field.id])) return form;
  return { ...form, inputs: { ...form.inputs, [field.id]: { entry: entryOf(field), unit } } };
}

/**
 * The form after a change of the preferences (SPEC-0001 R-19). Every field and result of a kind whose unit has changed is shown
 * in the new one, also if the brewer had switched it before (AC-31).
 *
 * `answered` is the core's answer to a form under the old preferences. A text that it isn't about keeps its old unit, so that its
 * number never changes its meaning.
 */
export function afterPreferenceChange(
  form: CalculatorForm,
  calculator: Calculator,
  answered: { form: CalculatorForm; evaluation: Evaluation } | null,
  before: Preferences | null,
  after: Preferences,
): CalculatorForm {
  const isAffected = (fields: readonly { id: string; kind: string }[], id: string) =>
    fields.some((each) => each.id === id && preferredUnit(before, each.kind) !== preferredUnit(after, each.kind));

  const redisplayed = (id: string, request: InputRequest): InputRequest => {
    if (request.entry.held !== undefined) return { entry: request.entry };
    const field =
      answered?.form.inputs[id] === request ? answered.evaluation.inputs.find((each) => each.id === id) : undefined;
    if (field !== undefined) return { entry: entryOf(field) };
    const kind = calculator.inputs.find((input) => input.id === id)?.kind ?? "";
    return { ...request, unit: request.unit ?? preferredUnit(before, kind) };
  };

  return {
    inputs: Object.fromEntries(
      Object.entries(form.inputs).map(([id, request]) => [
        id,
        isAffected(calculator.inputs, id) ? redisplayed(id, request) : request,
      ]),
    ),
    outputs: Object.fromEntries(
      Object.entries(form.outputs).flatMap(([id, request]) => {
        if (!isAffected(calculator.outputs, id)) return [[id, request]];
        return request.model == null ? [] : [[id, { model: request.model }]];
      }),
    ),
  };
}
