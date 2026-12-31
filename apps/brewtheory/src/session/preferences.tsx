import { createContext, useContext, useRef, useState, type ReactNode } from "react";
import {
  useCommands,
  type CalculatorForm,
  type CalculatorGroup,
  type CommandResult,
  type ErrorDto,
  type Evaluation,
  type Preferences,
  type PreferencesClient,
} from "../commands";
import { useForms, type Forms } from "./forms";
import { afterPreferenceChange } from "./units";

interface UnitPreferences {
  /** The preferences in effect, or `null` if they couldn't be loaded. */
  preferences: Preferences | null;
  /** Runs a command that changes them, and redisplays every calculator. Answers with the error, if there is one. */
  change: (command: (client: PreferencesClient) => Promise<CommandResult<Preferences>>) => Promise<ErrorDto | null>;
}

/** The core's answers to calculators' forms, by calculator id. */
type Answers = ReadonlyMap<string, { form: CalculatorForm; evaluation: Evaluation }>;

const PreferencesContext = createContext<UnitPreferences | null>(null);

interface PreferencesProviderProps {
  /** The preferences that the app started with. */
  initial: Preferences | null;
  /** Every calculator, whose forms follow the preferences. */
  groups: readonly CalculatorGroup[];
  children: ReactNode;
}

/** Keeps the unit preferences in effect, and the calculators' forms in step with them (SPEC-0001 R-19). */
export function PreferencesProvider({ initial, groups, children }: PreferencesProviderProps) {
  const commands = useCommands();
  const { current, replace } = useForms();
  const [preferences, setPreferences] = useState(initial);
  const latest = useRef(initial);
  /** The change before this one. Each change depends on the preferences that the last one left. */
  const queue = useRef<Promise<unknown>>(Promise.resolve());

  /** What each form holds, read while the units that its texts were typed in are still the preferred ones. */
  async function answersTo(forms: Forms): Promise<Answers> {
    const answers = new Map<string, { form: CalculatorForm; evaluation: Evaluation }>();
    await Promise.all(
      Object.entries(forms).map(async ([id, form]) => {
        const answer = await commands.calculators.evaluateCalculator(id, form);
        if (answer.status === "ok") answers.set(id, { form, evaluation: answer.data });
      }),
    );
    return answers;
  }

  /** The forms, shown in the units of `after`. */
  const redisplayed = (forms: Forms, answers: Answers, after: Preferences): Forms => {
    const calculators = groups.flatMap((group) => group.calculators);
    return Object.fromEntries(
      Object.entries(forms).map(([id, form]) => {
        const calculator = calculators.find((each) => each.id === id);
        const next =
          calculator === undefined
            ? form
            : afterPreferenceChange(form, calculator, answers.get(id) ?? null, latest.current, after);
        return [id, next];
      }),
    );
  };

  const run = async (command: Parameters<UnitPreferences["change"]>[0]) => {
    // What Clear removed too, because Undo can still bring it back.
    const [answers, clearedAnswers] = await Promise.all([answersTo(current().forms), answersTo(current().cleared)]);
    const result = await command(commands.preferences);
    if (result.status === "error") return result.error;
    const after = result.data;
    const { forms, cleared } = current();
    replace({ forms: redisplayed(forms, answers, after), cleared: redisplayed(cleared, clearedAnswers, after) });
    latest.current = after;
    setPreferences(after);
    return null;
  };
  const change: UnitPreferences["change"] = (command) => {
    const done = queue.current.then(() => run(command));
    queue.current = done;
    return done;
  };

  return <PreferencesContext value={{ preferences, change }}>{children}</PreferencesContext>;
}

/** The unit preferences in effect, and how to change them. */
export function usePreferences(): UnitPreferences {
  const context = useContext(PreferencesContext);
  if (context === null) throw new Error("usePreferences must be used inside <PreferencesProvider>");
  return context;
}
