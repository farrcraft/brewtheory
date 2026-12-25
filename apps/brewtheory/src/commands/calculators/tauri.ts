import { commands } from "../../bindings/commands";
import { toCommandResult } from "../result";
import type { CalculatorsClient } from "./client";

/** Calls the real calculators commands. */
export const tauriCalculators: CalculatorsClient = {
  listCalculators: () => toCommandResult(() => commands.listCalculators()),
  evaluateCalculator: (calculator, form) => toCommandResult(() => commands.evaluateCalculator(calculator, form)),
};
