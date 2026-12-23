import { commands } from "../../bindings/commands";
import { toCommandResult } from "../result";
import type { PreferencesClient } from "./client";

/** Calls the real preferences commands. */
export const tauriPreferences: PreferencesClient = {
  loadPreferences: (locale) => toCommandResult(() => commands.loadPreferences(locale)),
  setUnitSystem: (system) => toCommandResult(() => commands.setUnitSystem(system)),
  setUnitOverride: (kind, unit) => toCommandResult(() => commands.setUnitOverride(kind, unit)),
  clearUnitOverride: (kind) => toCommandResult(() => commands.clearUnitOverride(kind)),
  resetUnitOverrides: () => toCommandResult(() => commands.resetUnitOverrides()),
};
