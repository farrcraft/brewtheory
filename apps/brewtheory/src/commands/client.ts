import type {
  AppInfo,
  ConversionInfoDto_Serialize,
  ConvertedQuantityDto_Serialize,
  ErrorDto,
  ParamDto,
  ParsedQuantityDto,
  QuantityDto,
  WarningDto,
} from "../bindings/commands";

export type { AppInfo, ErrorDto, ParamDto, QuantityDto, WarningDto };

/** The value of an input field's text, as `parse_quantity` returns it. */
export type ParsedQuantity = ParsedQuantityDto;

// tauri-specta adds `_Serialize` to a type with an `Option` field, because the field would deserialize differently.
// The UI only ever receives these types, so it uses the plain names below.

/** A converted value, as `convert_quantity` returns it. */
export type ConvertedQuantity = ConvertedQuantityDto_Serialize;

/** What a conversion rests on, as `conversion_info` returns it. */
export type ConversionInfo = ConversionInfoDto_Serialize;

/** A command's answer: its value, or an error with a stable code (ADR-0003 Decision 3). */
export type CommandResult<T> = { status: "ok"; data: T } | { status: "error"; error: ErrorDto };

/**
 * Every call from the UI to the Rust side goes through this interface (ADR-0004). The Tauri implementation
 * wraps the generated bindings; the mock implementation lets the UI run in a plain browser (ADR-0002).
 * Add a method here, then implement it in both `tauri.ts` and `mock.ts`.
 *
 * Kinds and units are the core's stable codes, such as `"volume_large"` and `"gal"`. The methods that return a
 * `CommandResult` never reject: failures come back as errors.
 */
export interface CommandClient {
  /** Which implementation this is. The UI flags mock data so it is never mistaken for real data. */
  readonly kind: "tauri" | "mock";
  appInfo(): Promise<AppInfo>;
  /** Reads the raw text of an input field for a `kind` in `unit`. */
  parseQuantity(text: string, kind: string, unit: string): Promise<CommandResult<ParsedQuantity>>;
  /** Converts `value`, a `kind`, to the unit `to`. */
  convertQuantity(value: QuantityDto, kind: string, to: string): Promise<CommandResult<ConvertedQuantity>>;
  /** The source and validated range of a conversion, or `null` for an exact one. */
  conversionInfo(kind: string, from: string, to: string): Promise<CommandResult<ConversionInfo | null>>;
}
