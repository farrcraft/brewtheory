import { useEffect, useState } from "react";
import {
  toCommandResult,
  useCommands,
  type CalculatorGroup,
  type CommandClient,
  type Preferences,
  type SavedInputs,
} from "../commands";
import { deviceLocale } from "../locale";
import { PREFERENCES_FAILED_TEXT } from "../messages";

export type Startup =
  | { status: "loading" }
  | {
      status: "ready";
      groups: CalculatorGroup[];
      preferences: Preferences | null;
      /** The inputs saved before, by calculator id. */
      saved: Record<string, SavedInputs>;
      version: string | null;
      /** What couldn't be loaded, as texts. The rest of the app still works. */
      problems: string[];
    };

/** Loads what every screen needs. The core evaluates nothing before the preferences and the saved state are loaded. */
async function load(commands: CommandClient): Promise<Startup> {
  const [info, preferences, saved, list] = await Promise.all([
    toCommandResult(() => commands.appInfo()),
    commands.preferences.loadPreferences(deviceLocale()),
    commands.calculators.loadCalculators(),
    commands.calculators.listCalculators(),
  ]);
  const problems = [
    info.status === "error" && "Couldn't load the app information.",
    preferences.status === "error" && PREFERENCES_FAILED_TEXT,
    saved.status === "error" && "Couldn't load your saved inputs.",
    list.status === "error" && "Couldn't load the calculators.",
  ].filter((problem) => problem !== false);
  return {
    status: "ready",
    groups: list.status === "ok" ? list.data : [],
    preferences: preferences.status === "ok" ? preferences.data : null,
    saved: saved.status === "ok" ? saved.data : {},
    version: info.status === "ok" ? info.data.version : null,
    problems,
  };
}

export function useStartup(): Startup {
  const commands = useCommands();
  const [startup, setStartup] = useState<Startup>({ status: "loading" });

  useEffect(() => {
    let current = true;
    void load(commands).then((loaded) => {
      if (current) setStartup(loaded);
    });
    return () => {
      current = false;
    };
  }, [commands]);

  return startup;
}
