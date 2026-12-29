import { isTauri } from "@tauri-apps/api/core";
import type { CommandClient } from "./client";
import { tauriClient } from "./tauri";

export type {
  Calculator,
  CalculatorForm,
  CalculatorGroup,
  EvaluatedField,
  EvaluatedResult,
  Evaluation,
  ResultModel,
  ResultScale,
  SavedInputs,
} from "./calculators/client";
export type { AppInfo, CommandClient, ErrorDto, QuantityDto, WarningDto } from "./client";
export { CommandsProvider, useCommands } from "./context";
export { NO_FIXTURE_CODE, type Fixture } from "./fixture";
export { lastAnswer, useLatestAnswer, type LatestAnswer } from "./latest";
export type { KindPreference, Locale, Preferences, PreferencesClient, UnitOption } from "./preferences/client";
export { INTERNAL_ERROR_CODE, toCommandResult, type CommandResult } from "./result";
export type { ConversionInfo, ConvertedQuantity, ParsedQuantity } from "./units/client";

/**
 * Picks the command client: the mock in Vite's `mock` mode (`pnpm dev:mock`) or when the page isn't
 * running inside Tauri, otherwise the real one. The mock and its fixtures are a chunk of their own, which the native app
 * never loads. So nothing but tests may import `./mock` statically.
 */
export async function selectCommandClient(
  forceMock: boolean = import.meta.env.MODE === "mock",
  inTauri: boolean = isTauri(),
): Promise<CommandClient> {
  if (inTauri && !forceMock) return tauriClient;
  const { createMockClient } = await import("./mock");
  return createMockClient();
}
