import type {
  AppInfo,
  ErrorDto,
  GravityResultDto_Serialize,
  GravityUnitDto,
  ParamDto,
  QuantityDto,
  WarningDto,
} from "../bindings/commands";

export type { AppInfo, ErrorDto, GravityUnitDto, ParamDto, QuantityDto, WarningDto };

/**
 * A converted gravity, as `convert_gravity` returns it. tauri-specta names the type `GravityResultDto_Serialize`
 * because its `Option` field would deserialize differently; the UI only ever receives it.
 */
export type GravityResult = GravityResultDto_Serialize;

/** A command's answer: its value, or an error with a stable code (ADR-0003 Decision 3). */
export type CommandResult<T> = { status: "ok"; data: T } | { status: "error"; error: ErrorDto };

/**
 * Every call from the UI to the Rust side goes through this interface (ADR-0004). The Tauri implementation
 * wraps the generated bindings; the mock implementation lets the UI run in a plain browser (ADR-0002).
 * Add a method here, then implement it in both `tauri.ts` and `mock.ts`.
 */
export interface CommandClient {
  /** Which implementation this is. The UI flags mock data so it is never mistaken for real data. */
  readonly kind: "tauri" | "mock";
  appInfo(): Promise<AppInfo>;
  /** Converts a gravity reading (SG only, for now) to `to`. Never rejects: failures come back as errors. */
  convertGravity(input: QuantityDto, to: GravityUnitDto): Promise<CommandResult<GravityResult>>;
}
