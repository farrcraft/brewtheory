import { isTauri } from "@tauri-apps/api/core";
import type { CommandClient } from "./client";
import { createMockClient } from "./mock";
import { tauriClient } from "./tauri";

export type { AppInfo, CommandClient, ErrorDto, QuantityDto, WarningDto } from "./client";
export { CommandsProvider, useCommands } from "./context";
export { NO_FIXTURE_CODE, type Fixture } from "./fixture";
export { createMockClient, mockFixtures } from "./mock";
export type { KindPreference, Locale, Preferences, UnitOption } from "./preferences/client";
export { INTERNAL_ERROR_CODE, type CommandResult } from "./result";
export type { ConversionInfo, ConvertedQuantity, ParsedQuantity } from "./units/client";

/**
 * Picks the command client: the mock in Vite's `mock` mode (`pnpm dev:mock`) or when the page isn't
 * running inside Tauri, otherwise the real one.
 */
export function selectCommandClient(
  forceMock: boolean = import.meta.env.MODE === "mock",
  inTauri: boolean = isTauri(),
): CommandClient {
  return forceMock || !inTauri ? createMockClient() : tauriClient;
}
