import type { AppInfo } from "../bindings/commands";

export type { AppInfo };

/**
 * Every call from the UI to the Rust side goes through this interface (ADR-0004). The Tauri implementation
 * wraps the generated bindings; the mock implementation lets the UI run in a plain browser (ADR-0002).
 * Add a method here, then implement it in both `tauri.ts` and `mock.ts`.
 */
export interface CommandClient {
  /** Which implementation this is. The UI flags mock data so it is never mistaken for real data. */
  readonly kind: "tauri" | "mock";
  appInfo(): Promise<AppInfo>;
}
