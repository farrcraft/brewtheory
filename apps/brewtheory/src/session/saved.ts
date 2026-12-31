import type { CalculatorForm, CommandResult, Evaluation, SavedInputs } from "../commands";

/** The form of a calculator with these saved inputs. The core shows and checks them as it does any other (SPEC-0002 R-34). */
export const restoredForm = (inputs: SavedInputs): CalculatorForm => ({
  inputs: Object.fromEntries(
    Object.entries(inputs).map(([id, quantity]) => [
      id,
      { entry: quantity === null ? { typed: "" } : { held: quantity } },
    ]),
  ),
  outputs: {},
});

/** What to save of a form that the core has answered. An input that the brewer hasn't touched isn't in it. */
export const inputsToSave = (form: CalculatorForm, evaluation: Evaluation): SavedInputs =>
  Object.fromEntries(
    evaluation.inputs.filter(({ id }) => form.inputs[id] !== undefined).map(({ id, quantity }) => [id, quantity]),
  );

/** The inputs as text, the same for every order of their ids. */
const textOf = (inputs: SavedInputs) => JSON.stringify(Object.entries(inputs).sort(([a], [b]) => (a < b ? -1 : 1)));

/**
 * Saves inputs as they change (SPEC-0002 R-15). One save runs at a time. Meanwhile only the latest inputs of each calculator
 * wait, so fast typing doesn't queue up disk writes. Inputs that are already saved aren't saved again,
 * but after a failure the next answer tries once more.
 *
 * `stored` is what the app started with. `onFailure` hears whether any calculator's last save has failed.
 */
export function createInputsSaver(
  save: (calculator: string, inputs: SavedInputs) => Promise<CommandResult<null>>,
  stored: Readonly<Record<string, SavedInputs>>,
  onFailure: (hasFailed: boolean) => void,
): (calculator: string, inputs: SavedInputs) => void {
  const waiting = new Map<string, SavedInputs>();
  const saved = new Map(Object.entries(stored).map(([id, inputs]) => [id, textOf(inputs)]));
  const failed = new Set<string>();
  let isSaving = false;

  async function saveWaiting() {
    isSaving = true;
    for (let [next] = waiting; next !== undefined; [next] = waiting) {
      const [calculator, inputs] = next;
      waiting.delete(calculator);
      const result = await save(calculator, inputs);
      if (result.status === "error") {
        failed.add(calculator);
      } else {
        failed.delete(calculator);
      }
      onFailure(failed.size > 0);
    }
    isSaving = false;
  }

  return (calculator, inputs) => {
    const text = textOf(inputs);
    if (!failed.has(calculator) && text === (saved.get(calculator) ?? textOf({}))) return;
    saved.set(calculator, text);
    waiting.set(calculator, inputs);
    if (!isSaving) void saveWaiting();
  };
}
