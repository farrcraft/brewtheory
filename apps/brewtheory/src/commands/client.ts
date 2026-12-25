import type { AppInfo, ErrorDto, ParamDto, QuantityDto, WarningDto } from "../bindings/commands";
import type { CalculatorsClient } from "./calculators/client";
import type { PreferencesClient } from "./preferences/client";
import type { UnitsClient } from "./units/client";

export type { AppInfo, ErrorDto, ParamDto, QuantityDto, WarningDto };

/**
 * Every call from the UI to the Rust side goes through this interface (ADR-0004), which has one member per feature
 * (ADR-0008). The Tauri implementation wraps the generated bindings; the mock implementation lets the UI run in a plain
 * browser (ADR-0002). Add a method to its feature's `client.ts`, then implement it in that folder's `tauri.ts` and
 * `mock.ts`.
 */
export interface CommandClient {
  /** Which implementation this is. The UI flags mock data so it is never mistaken for real data. */
  readonly kind: "tauri" | "mock";
  appInfo(): Promise<AppInfo>;
  readonly calculators: CalculatorsClient;
  readonly preferences: PreferencesClient;
  readonly units: UnitsClient;
}
