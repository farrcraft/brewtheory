import { commands } from "../../bindings/commands";
import { toCommandResult } from "../result";
import type { UnitsClient } from "./client";

/** Calls the real units commands. */
export const tauriUnits: UnitsClient = {
  parseQuantity: (text, kind, unit) => toCommandResult(() => commands.parseQuantity(text, kind, unit)),
  convertQuantity: (value, kind, to) => toCommandResult(() => commands.convertQuantity(value, kind, to)),
  conversionInfo: (kind, from, to) => toCommandResult(() => commands.conversionInfo(kind, from, to)),
};
