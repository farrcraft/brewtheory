import { createContext, useContext, useRef, useState, type ReactNode } from "react";
import { useCommands, type CalculatorForm, type Evaluation, type SavedInputs } from "../commands";
import { createInputsSaver, inputsToSave, restoredForm } from "./saved";

export type Forms = Readonly<Record<string, CalculatorForm>>;

/** The calculators' forms, by calculator id. */
export interface FormsState {
  forms: Forms;
  /** What was in each form before Clear, until its next edit (SPEC-0002 R-14). */
  cleared: Forms;
}

interface FormsStore {
  state: FormsState;
  /** The state as it is by now, also for code that started before the last render. */
  current: () => FormsState;
  replace: (state: FormsState) => void;
  /** Saves a calculator's inputs, unless they are saved already. */
  save: (calculator: string, inputs: SavedInputs) => void;
  /** Whether the latest inputs of a calculator couldn't be saved. */
  saveFailed: boolean;
}

const FormsContext = createContext<FormsStore | null>(null);

/** Nothing typed and nothing switched: the core fills in the defaults. */
const UNTOUCHED: CalculatorForm = { inputs: {}, outputs: {} };

const isUntouched = ({ inputs, outputs }: CalculatorForm) =>
  Object.keys(inputs).length === 0 && Object.keys(outputs).length === 0;

const without = (forms: Forms, id: string): Forms =>
  Object.fromEntries(Object.entries(forms).filter(([each]) => each !== id));

interface CalculatorFormsProviderProps {
  /** The inputs that the app started with, by calculator id. */
  saved: Readonly<Record<string, SavedInputs>>;
  children: ReactNode;
}

/** Keeps what is in each calculator's form, whichever screen is open, and saves the inputs (SPEC-0002 R-15). */
export function CalculatorFormsProvider({ saved, children }: CalculatorFormsProviderProps) {
  const { calculators } = useCommands();
  const [state, setState] = useState<FormsState>(() => ({
    forms: Object.fromEntries(Object.entries(saved).map(([id, inputs]) => [id, restoredForm(inputs)])),
    cleared: {},
  }));
  const [saveFailed, setSaveFailed] = useState(false);
  const [save] = useState(() =>
    createInputsSaver((id, inputs) => calculators.saveCalculatorInputs(id, inputs), saved, setSaveFailed),
  );
  const latest = useRef(state);
  const current = () => latest.current;
  const replace = (next: FormsState) => {
    latest.current = next;
    setState(next);
  };
  return <FormsContext value={{ state, current, replace, save, saveFailed }}>{children}</FormsContext>;
}

/** Every calculator's form, for what changes them all. */
export function useForms(): FormsStore {
  const store = useContext(FormsContext);
  if (store === null) throw new Error("the calculators' forms must be used inside <CalculatorFormsProvider>");
  return store;
}

interface CalculatorFormState {
  form: CalculatorForm;
  /** The form as it is by now, also for code that started before the last render. */
  current: () => CalculatorForm;
  /** Replaces the form with an edited one. After that, Clear can't be undone. */
  setForm: (form: CalculatorForm) => void;
  /** Empties the form, and ends its one-off switches. An untouched form stays as it is. */
  clear: () => void;
  /** Brings back what was there before Clear, or is `null` if there is nothing to bring back. */
  undoClear: (() => void) | null;
  /** Saves the inputs of a form that the core has answered, unless the form has changed since. */
  saveAnswered: (form: CalculatorForm, evaluation: Evaluation) => void;
  saveFailed: boolean;
}

/** The form of the calculator `id`, and what can be done with it. */
export function useCalculatorForm(id: string): CalculatorFormState {
  const { state, current, replace, save, saveFailed } = useForms();
  const currentForm = () => current().forms[id] ?? UNTOUCHED;
  const before = state.cleared[id];
  return {
    form: state.forms[id] ?? UNTOUCHED,
    current: currentForm,
    setForm: (form) => {
      const { forms, cleared } = current();
      replace({ forms: { ...forms, [id]: form }, cleared: without(cleared, id) });
    },
    clear: () => {
      const form = currentForm();
      // A second press must not lose what the first one cleared.
      if (isUntouched(form)) return;
      const { forms, cleared } = current();
      replace({ forms: without(forms, id), cleared: { ...cleared, [id]: form } });
    },
    undoClear:
      before === undefined
        ? null
        : () => {
            const { forms, cleared } = current();
            replace({ forms: { ...forms, [id]: cleared[id] ?? before }, cleared: without(cleared, id) });
          },
    saveAnswered: (form, evaluation) => {
      if (currentForm() === form) save(id, inputsToSave(form, evaluation));
    },
    saveFailed,
  };
}
