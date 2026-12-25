import { commands } from "../../bindings/commands";
import { toCommandResult } from "../result";
import type { CalculatorsClient } from "./client";

/** Calls the real calculators commands. */
export const tauriCalculators: CalculatorsClient = {
  listCalculators: () => toCommandResult(() => commands.listCalculators()),
  evaluateCalculator: (calculator, form) => toCommandResult(() => commands.evaluateCalculator(calculator, form)),
  loadCalculators: () => toCommandResult(() => commands.loadCalculators()),
  saveCalculatorInputs: (calculator, inputs) =>
    toCommandResult(() => commands.saveCalculatorInputs(calculator, inputs)),
  setDefaultModel: (calculator, output, model) =>
    toCommandResult(() => commands.setDefaultModel(calculator, output, model)),
  resetDefaultModel: (calculator, output) => toCommandResult(() => commands.resetDefaultModel(calculator, output)),
};
