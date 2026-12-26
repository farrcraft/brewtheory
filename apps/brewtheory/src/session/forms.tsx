import { createContext, useContext, useState, type ReactNode } from "react";
import type { CalculatorForm } from "../commands";

type Forms = Record<string, CalculatorForm>;

const FormsContext = createContext<{ forms: Forms; setForm: (id: string, form: CalculatorForm) => void } | null>(null);

/** Nothing typed and nothing switched: the core fills in the defaults. */
const UNTOUCHED: CalculatorForm = { inputs: {}, outputs: {} };

/** Keeps what is in each calculator's form while the app runs, whichever screen is open (SPEC-0002 R-15). */
export function CalculatorFormsProvider({ children }: { children: ReactNode }) {
  const [forms, setForms] = useState<Forms>({});
  const setForm = (id: string, form: CalculatorForm) => {
    setForms((all) => ({ ...all, [id]: form }));
  };
  return <FormsContext value={{ forms, setForm }}>{children}</FormsContext>;
}

/** The form of the calculator `id`, and how to replace it. */
export function useCalculatorForm(id: string): [form: CalculatorForm, setForm: (form: CalculatorForm) => void] {
  const context = useContext(FormsContext);
  if (context === null) throw new Error("useCalculatorForm must be used inside <CalculatorFormsProvider>");
  return [
    context.forms[id] ?? UNTOUCHED,
    (form) => {
      context.setForm(id, form);
    },
  ];
}
