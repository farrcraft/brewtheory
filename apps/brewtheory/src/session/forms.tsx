import { createContext, useContext, useRef, useState, type ReactNode } from "react";
import type { CalculatorForm } from "../commands";

export type Forms = Readonly<Record<string, CalculatorForm>>;

interface FormsStore {
  forms: Forms;
  /** The forms as they are by now, also for code that started before the last render. */
  current: () => Forms;
  replace: (forms: Forms) => void;
}

const FormsContext = createContext<FormsStore | null>(null);

/** Nothing typed and nothing switched: the core fills in the defaults. */
const UNTOUCHED: CalculatorForm = { inputs: {}, outputs: {} };

/** Keeps what is in each calculator's form while the app runs, whichever screen is open (SPEC-0002 R-15). */
export function CalculatorFormsProvider({ children }: { children: ReactNode }) {
  const [forms, setForms] = useState<Forms>({});
  const latest = useRef(forms);
  const current = () => latest.current;
  const replace = (next: Forms) => {
    latest.current = next;
    setForms(next);
  };
  return <FormsContext value={{ forms, current, replace }}>{children}</FormsContext>;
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
  setForm: (form: CalculatorForm) => void;
}

/** The form of the calculator `id`, and how to replace it. */
export function useCalculatorForm(id: string): CalculatorFormState {
  const { forms, current, replace } = useForms();
  return {
    form: forms[id] ?? UNTOUCHED,
    current: () => current()[id] ?? UNTOUCHED,
    setForm: (form) => {
      replace({ ...current(), [id]: form });
    },
  };
}
