import { isTauri } from "@tauri-apps/api/core";
import type { CommandClient } from "./client";
import { createMockClient } from "./mock";
import { tauriClient } from "./tauri";

export type {
  AppInfo,
  CommandClient,
  CommandResult,
  ConversionInfo,
  ConvertedQuantity,
  ErrorDto,
  ParsedQuantity,
  QuantityDto,
  WarningDto,
} from "./client";
export { CommandsProvider, useCommands } from "./context";
export { createMockClient, mockFixtures, NO_FIXTURE_CODE, type Fixture } from "./mock";
export { INTERNAL_ERROR_CODE } from "./tauri";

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
